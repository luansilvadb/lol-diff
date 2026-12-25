//! One test for each error a review found, by hand where there is something to work out.

mod common;

use combat::{Aim, Counted, Effect, PacketEffect, Rule};
use common::{at_11, close, fighter, on_hits, person, struck, TEN_LEVELS};
use fighters::Person;

fn again(fighter: &combat::Fighter) -> f64 {
    let share = |effect: &Effect| match effect {
        Effect::Rule(Rule::OnHitAgain { share }) => Some(*share),
        _ => None,
    };
    fighter.effects.iter().filter_map(share).sum()
}

#[test]
fn the_second_punch_adds_what_the_sheet_says_and_no_more() {
    let sett = fighter(&at_11("Sett"), &[]);
    let attack = 60.0 + 4.0 * TEN_LEVELS;
    // For each punch of the left hand 0.78 of a right one, and 0.89 times 55 of its bonus at 11.
    let by_hand = attack + 0.78 * attack + 0.89 * 55.0;
    let share = again(&sett);
    close(share, 0.78);
    let found = sett.stats.base_attack_damage + on_hits(&sett).iter().sum::<f64>() * (1.0 + share);
    close(found, by_hand);
    // What an item adds to each hit is applied by both hands.
    let bow = fighter(&at_11("Sett"), &["Recurve Bow"]);
    close(on_hits(&bow).iter().sum::<f64>() - on_hits(&sett).iter().sum::<f64>(), 15.0);
}

#[test]
fn ksante_shields_himself_alone_or_not() {
    for alone in [true, false] {
        let ksante = fighter(&Person { alone, ..person("KSante", 11) }, &[]);
        let shields = |aim| {
            let mut packets = ksante.abilities[2].packets.iter();
            packets.any(|packet| matches!(packet.effect, PacketEffect::Shield { .. }) && packet.aim == aim)
        };
        assert!(shields(Aim::Caster), "alone: {alone}");
    }
}

#[test]
fn what_opens_around_skarner_is_not_aimed() {
    let skarner = fighter(&at_11("Skarner"), &[]);
    let around = &skarner.abilities[1];
    assert!(!around.aimed, "{around:?}");
    assert!(matches!(around.shape, combat::Shape::Area { .. }), "{:?}", around.shape);
}

/// What Pix adds to each attack and to each hit beyond what the ability power asks for.
fn pix(items: &[&str]) -> (f64, f64) {
    let lulu = fighter(&Person { alone: false, ..at_11("Lulu") }, items);
    let each = lulu.effects.iter().filter_map(|effect| match effect {
        Effect::EveryNth { counted: Counted::ATTACKS, every: 1, hits, .. } => Some(struck(&lulu, hits)[1]),
        _ => None,
    });
    (each.sum::<f64>() - 0.15 * lulu.stats.ability_power, on_hits(&lulu)[1])
}

#[test]
fn pix_fires_as_lulu_attacks_and_not_as_something_lands() {
    let (each, landing) = pix(&[]);
    // Three bolts of 25 at 11.
    close(each, 75.0);
    close(landing, 0.0);
    // Bolts and chains repeat what goes off as they land, which leaves it out.
    for name in ["Runaan's Hurricane", "Statikk Shiv"] {
        let (each, landing) = pix(&[name]);
        close(each, 75.0);
        close(landing, 0.0);
    }
}

#[test]
fn casting_harder_costs_what_the_keys_cost() {
    // Cassiopeia presses the short key about once a second: at 16 some 60 mana a second in all,
    // for the 8 s it lasts, and not every key as if each were pressed as often as that one.
    let cassiopeia = fighter(&person("Cassiopeia", 16), &["Actualizer"]);
    let paid = cassiopeia.abilities.last().expect("the button").mana_cost;
    assert!((440.0..=510.0).contains(&paid), "{paid}");
}
