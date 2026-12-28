//! What a key gives and takes besides its damage, where the text of the game says more than the
//! reading of the records had.

mod common;

use combat::{Ability, Aim, AllyPick, BoostStat, Effect, Fighter, PacketEffect, StateKind};
use common::{at_11, fighter, key, on, struck, target, triggered};
use fighters::Person;
use gamedata::kit::Slot;
use gamedata::kit::Slot::Q;

const W: usize = 1;
const R: usize = 3;

/// How much of a stat the ability moves, for how long and of whom.
fn moved(made: &Fighter, ability: &Ability, wanted: BoostStat) -> Vec<(f64, f64, Aim)> {
    let of = |packet: &combat::Packet| match packet.effect {
        PacketEffect::Boost { stat, seconds } if stat == wanted => {
            Some((on(made, &packet.amount), seconds, packet.aim))
        }
        _ => None,
    };
    ability.packets.iter().filter_map(of).collect()
}

#[test]
fn a_curse_weakens_whoever_it_lands_on() {
    // Everybody hurts who Vladimir cursed 10% more for four seconds: what is aimed at an enemy is what
    // it takes away.
    let vladimir = fighter(&at_11("Vladimir"), &[]);
    let curse = moved(&vladimir, &vladimir.abilities[R], BoostStat::DamageReduction);
    assert_eq!(curse, [(0.1, 4.0, Aim::Enemy)]);
    // The riposte slows attacks by a quarter for two.
    let fiora = fighter(&at_11("Fiora"), &[]);
    assert_eq!(moved(&fiora, &fiora.abilities[W], BoostStat::AttackSpeed), [(0.25, 2.0, Aim::Enemy)]);
}

#[test]
fn rage_at_its_fullest_is_what_the_ultimate_leaves() {
    // Undying Rage gives fury, which is worth critical strikes for as long as it lasts.
    let tryndamere = fighter(&at_11("Tryndamere"), &[]);
    let rage = tryndamere.abilities.last().expect("the ultimate");
    let undying = rage.packets.iter().any(
        |packet| matches!(packet.effect, PacketEffect::State { kind: StateKind::Undying, seconds } if seconds == 5.0),
    );
    assert!(undying);
    assert_eq!(moved(&tryndamere, rage, BoostStat::CritChance), [(0.1, 5.0, Aim::Caster)]);
}

#[test]
fn what_only_a_full_bar_of_fury_does_is_not_counted_on() {
    // Slice and Dice cuts 30% of the armor at this rank, but only with fury, which he spends on it
    // now and then: the key gets a share of the cut.
    let renekton = fighter(&at_11("Renekton"), &[]);
    let cuts = renekton.abilities[2].packets.iter();
    let cut = cuts.filter(|packet| matches!(packet.effect, PacketEffect::Reduction { .. })).map(|p| &p.amount);
    let cut: f64 = cut.map(|amount| on(&renekton, amount)).sum();
    assert!(cut > 0.0 && cut < 0.3, "{cut}");
    let olaf = fighter(&at_11("Olaf"), &[]);
    // The axe slows for longer the farther it flew: one second up close, where he throws it.
    let slow = olaf.abilities[0].slows.first().expect("it slows");
    assert!((1.0..3.0).contains(&slow.seconds), "{}", slow.seconds);
    assert!(key("Olaf", Q).controls.iter().all(|control| !control.conditional));
}

#[test]
fn kalista_throws_a_friend_who_nobody_can_touch_on_the_way() {
    let sheet = key("Kalista", Slot::R);
    assert!(sheet.controls.iter().all(|control| !control.conditional), "whoever is hit is knocked back");
    let made = fighter(&Person { alone: false, ..at_11("Kalista") }, &[]);
    let flies = made.abilities.iter().flat_map(|key| &key.packets).find_map(|packet| match packet.effect {
        PacketEffect::State { kind: StateKind::Untargetable, .. } => Some(packet.aim),
        _ => None,
    });
    assert!(matches!(flies, Some(Aim::Ally(pick)) if pick != AllyPick::NeediestOrCaster), "{flies:?}");
}

#[test]
fn all_out_is_another_way_to_fight() {
    // K'Sante's marks take more of the health once he let go of his shield.
    let ksante = fighter(&at_11("KSante"), &[]);
    let more: Vec<f64> = ksante
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Echo { ability: 3, hits, .. } => Some(struck(&ksante, hits).iter().sum()),
            _ => None,
        })
        .collect();
    assert!(more.len() == 2 && more.iter().all(|damage| *damage > 0.0 && *damage < 0.1 * target().health), "{more:?}");
}

#[test]
fn a_takedown_that_heals_is_worth_it_in_the_fight() {
    // Of all that dies near Trundle, the champions: 4% of the health of the one who fell.
    let trundle = fighter(&at_11("Trundle"), &[]);
    let heal = triggered(&trundle).find(|(when, ..)| **when == combat::Event::Takedown).expect("he heals");
    let healed: f64 = heal.2.packets.iter().map(|packet| on(&trundle, &packet.amount)).sum();
    assert!((0.03..0.06).contains(&(healed / target().health)), "{healed}");
}
