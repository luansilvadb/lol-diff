//! Abilities held for more, and blows that land harder on whoever is about to fall.

mod common;

use combat::{BoostStat, Condition, ControlKind, Effect, Event, Fighter, PacketEffect};
use common::{at_11, cast, close, fighter, key, triggered};
use fighters::Person;
use gamedata::kit::Slot;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn power(made: &Fighter) -> (f64, f64) {
    let stats = &made.stats;
    (stats.base_attack_damage + stats.bonus_attack_damage, stats.bonus_attack_damage)
}

#[test]
fn an_axe_held_for_two_seconds_does_all_it_can() {
    let sion = fighter(&at_11("Sion"), &["Titanic Hydra"]);
    let axe = &sion.abilities[Q];
    // 350 and 240% of his attack damage at rank 5, not the 90 and 80% of letting go at once.
    close(cast(&sion, axe)[0], 350.0 + 2.4 * power(&sion).0);
    // He stands where he began, and they see it.
    assert_eq!((axe.cast_time, axe.held, axe.rooted), (2.0, 0.0, 2.0));
    let stuns: Vec<f64> = axe.controls.iter().filter(|c| c.kind == ControlKind::Stun).map(|c| c.seconds).collect();
    assert_eq!(stuns, [2.25]);
}

#[test]
fn the_others_that_grow_while_held_take_as_long_as_the_game_lists() {
    let varus = fighter(&at_11("Varus"), &["Youmuu's Ghostblade"]);
    close(cast(&varus, &varus.abilities[Q])[0], 1.7 * (250.0 + 0.8 * power(&varus).1));
    // He walks and aims all the while.
    assert_eq!((varus.abilities[Q].cast_time, varus.abilities[Q].held), (1.25, 1.25));
    let galio = fighter(&Person { ranks: Some([5, 3, 1, 2]), ..at_11("Galio") }, &[]);
    close(cast(&galio, &galio.abilities[W])[1], 120.0);
    assert_eq!(galio.abilities[W].cast_time, 1.25);
    let taunt = galio.abilities[W].controls.iter().find(|c| c.kind == ControlKind::Stun);
    assert_eq!(taunt.map(|c| c.seconds), Some(1.5));
}

#[test]
fn nobody_holds_a_punch_that_attacks_are_worth_more_than() {
    // 300 and 150% at rank 5 against 120 and 60%, for a second and a quarter.
    let vi = fighter(&at_11("Vi"), &[]);
    close(cast(&vi, &vi.abilities[Q])[0], 300.0 + 1.5 * power(&vi).1);
    assert_eq!(vi.abilities[Q].cast_time, 1.25);
    let rich = ["Infinity Edge", "Phantom Dancer", "Bloodthirster", "Navori Flickerblade", "Lord Dominik's Regards"];
    let first = fighter(&Person { ranks: Some([1, 5, 3, 2]), ..at_11("Vi") }, &rich);
    close(cast(&first, &first.abilities[Q])[0], 40.0 + 0.6 * power(&first).1);
    assert_eq!((first.abilities[Q].cast_time, first.abilities[Q].held), (0.0, 0.0));
}

#[test]
fn what_is_no_time_held_is_no_charge() {
    // Farther, not longer: he goes some of the way from the least to the most ("based on distance
    // travelled"), whatever his attacks are worth meanwhile.
    let sion = fighter(&at_11("Sion"), &[]);
    let bonus = power(&sion).1;
    let (least, most) = (300.0 + 0.4 * bonus, 900.0 + 1.2 * bonus);
    close(cast(&sion, &sion.abilities[R])[0], least + 0.4 * (most - least));
    assert_eq!((sion.abilities[R].cast_time, sion.abilities[R].held), (0.125, 0.0));
    // A hammer held up throws its target out of the fight.
    let poppy = fighter(&at_11("Poppy"), &[]);
    close(cast(&poppy, &poppy.abilities[R])[0], 150.0 + 0.45 * power(&poppy).1);
}

/// What the key does on top to whoever is below that share of their health.
fn below(made: &Fighter, place: usize, share: f64) -> [f64; 3] {
    let found = triggered(made).find(|(on, when, _)| {
        matches!(on, Event::Counted(counted) if counted.abilities == 1 << place)
            && when.contains(&Condition::TargetBelow(share))
    });
    let (_, _, does) = found.unwrap_or_else(|| panic!("nothing more below {share}"));
    cast(made, does)
}

#[test]
fn some_strikes_hurt_more_those_about_to_fall() {
    let pantheon = fighter(&at_11("Pantheon"), &["Youmuu's Ghostblade"]);
    let bonus = power(&pantheon).1;
    // The thrust itself, and what takes its place below a fifth of the health.
    close(cast(&pantheon, &pantheon.abilities[Q])[0], 190.0 + 1.15 * bonus);
    close(below(&pantheon, Q, 0.2)[0], (455.0 + 2.3 * bonus) - (190.0 + 1.15 * bonus));
    let evelynn = fighter(&at_11("Evelynn"), &["Rabadon's Deathcap"]);
    close(below(&evelynn, R, 0.3)[1], (600.0 - 250.0) + (1.8 - 0.75) * evelynn.stats.ability_power);
    let shaco = fighter(&at_11("Shaco"), &["Rabadon's Deathcap"]);
    close(below(&shaco, E, 0.3)[1], 0.5 * (120.0 + 0.6 * shaco.stats.ability_power));
    let kogmaw = fighter(&at_11("KogMaw"), &[]);
    // Read with 40% of the health missing, where the ordinary shot has two thirds of its half more.
    close(below(&kogmaw, R, 0.4)[1], 280.0 - (140.0 + 70.0 * 2.0 / 3.0));
}

#[test]
fn a_bomb_grows_with_what_hits_its_target() {
    let bomb = |items: &[&str]| {
        let made = fighter(&Person { ranks: Some([1, 3, 5, 2]), ..at_11("Tristana") }, items);
        let (_, _, does) = triggered(&made)
            .find(|(on, _, does)| {
                matches!(on, Event::Counted(counted) if counted.abilities == 1 << E) && !does.packets.is_empty()
            })
            .expect("it goes off");
        let whole = 160.0 + 0.8 * power(&made).1 + 0.5 * made.stats.ability_power;
        (cast(&made, does)[0] / (whole * (1.0 + 0.4 * made.stats.crit_chance * (made.stats.crit_damage - 1.0))), made)
    };
    // A quarter more for each hit in its four seconds, and never more than double.
    let (slow, made) = bomb(&[]);
    let attacks = 4.0 * made.stats.attack_speed;
    assert!(attacks < 4.0 && slow >= 1.0 + 0.25 * attacks - 0.005 && slow <= 2.005, "{slow} with {attacks}");
    let (fast, _) = bomb(&["Kraken Slayer", "Phantom Dancer", "Berserker's Greaves"]);
    close(fast, 2.0);
    assert!(key("Tristana", Slot::E).ranks == 5 && W == 1);
}

#[test]
fn a_punch_is_let_go_when_her_blows_and_other_keys_are_worth_more() {
    // By a bare attack she would still hold it: what her attacks carry and her other keys add up to more.
    let vi = fighter(&at_11("Vi"), &["Sundered Sky", "Black Cleaver", "Plated Steelcaps"]);
    assert_eq!(vi.abilities[Q].cast_time, 0.0);
}

#[test]
fn the_blight_is_set_off_harder_only_by_a_held_arrow() {
    let blight = |items: &[&str]| {
        let varus = fighter(&at_11("Varus"), items);
        let stacks = varus.effects.iter().find_map(|effect| match effect {
            Effect::Stored { release: Some(0), first, .. } => Some(first[0].damage.terms[0].coef),
            _ => None,
        });
        (stacks.expect("the arrow releases it"), varus.abilities[Q].cast_time)
    };
    let (held, cast) = blight(&["Youmuu's Ghostblade"]);
    assert_eq!(cast, 1.25);
    let (let_go, cast) = blight(&["Youmuu's Ghostblade", "The Collector", "Serylda's Grudge"]);
    assert_eq!(cast, 0.0);
    // Up to 70% more, by the time it is charged.
    close(held, 1.7 * let_go);
}

#[test]
fn what_only_holds_longer_or_farther_is_held_halfway() {
    // From 0.4 to 0.9 s, unstoppable and hardened all the while; stunned from 0.5 to 1.75 s.
    let ksante = fighter(&at_11("KSante"), &[]);
    let guard = &ksante.abilities[W];
    assert_eq!((guard.cast_time, guard.held), (0.65, 0.25));
    let stuns = |made: &combat::Ability| -> Vec<f64> {
        made.controls.iter().filter(|c| c.kind == ControlKind::Stun).map(|c| c.seconds).collect()
    };
    assert_eq!(stuns(guard), [1.125]);
    let hardened = guard.packets.iter().find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::DamageReduction, seconds } => Some(seconds),
        _ => None,
    });
    assert_eq!(hardened, Some(0.65));
    // Stunned from 0.25 to 1.25 s.
    let viego = fighter(&at_11("Viego"), &[]);
    assert_eq!((viego.abilities[W].cast_time, stuns(&viego.abilities[W])), (0.5, vec![0.75]));
    // The beam goes from 750 to 1700, in a second and a half.
    let xerath = fighter(&at_11("Xerath"), &[]);
    assert_eq!((xerath.abilities[Q].range, xerath.abilities[Q].held), (1225.0, 0.75));
}
