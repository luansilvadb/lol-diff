//! Seven more champions whose sheets were corrected with no test to keep them so, by hand at level 11.

mod common;

use combat::{Delivery, Effect, Fighter, PacketEffect};
use common::{at_11, cast, close, fighter, key, on, struck, target};
use gamedata::kit::Slot;

fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

#[test]
fn jayce_s_orb_meets_the_gate_half_of_the_time() {
    let jayce = made("Jayce");
    // 244 at rank 5, and 40% more in one throw of every two.
    close(cast(&jayce, &jayce.abilities[1])[0], 244.0 * 1.2);
    // The swap empowers the next attack in one form only: every other press of the key.
    close(cast(&jayce, &jayce.abilities[6])[1], 95.0 / 2.0);
}

#[test]
fn khazix_opens_a_fight_unseen() {
    let khazix = made("Khazix");
    let opening = khazix.effects.iter().find_map(|effect| match effect {
        Effect::OnCooldown { counted, cooldown, hits } if counted.attacks => Some((*cooldown, struck(&khazix, hits))),
        _ => None,
    });
    let (cooldown, [physical, magic, pure]) = opening.expect("the first attack hurts more");
    // Once: a fight lasts less than the minute it waits.
    assert_eq!((cooldown, physical, pure), (60.0, 0.0, 0.0));
    close(magic, 92.0);
}

#[test]
fn twisted_fate_picks_a_card_on_the_move_and_leaps_nowhere() {
    let tf = made("TwistedFate");
    assert_eq!((key("TwistedFate", Slot::W).cast_time, tf.abilities[1].resets_attack), (0.0, true));
    // The ultimate is a way to another lane: 5500 units are no dash of a fight.
    assert!(tf.abilities.iter().all(|ability| ability.dash == 0.0), "{:?}", tf.abilities);
}

#[test]
fn ksante_all_out_adds_a_tenth_to_his_charge() {
    let ksante = made("KSante");
    let more = ksante.effects.iter().find_map(|effect| match effect {
        Effect::Echo { ability: 3, copied: 0b10, hits, .. } => Some(struck(&ksante, hits)),
        _ => None,
    });
    // Not held, the charge deals 45 and 8% of the target's health at rank 1.
    close(more.expect("more with the charge")[2], 0.1 * (45.0 + 0.08 * target().health));
}

#[test]
fn leblanc_s_copy_of_the_leap_leaps_too() {
    let leblanc = made("Leblanc");
    assert_eq!((leblanc.abilities[1].dash, leblanc.abilities[3].dash), (600.0, 600.0));
}

#[test]
fn malzahar_s_zone_hurts_only_while_someone_stands_in_it() {
    let malzahar = made("Malzahar");
    let zone = malzahar.abilities[3].packets.iter().find_map(|packet| match (packet.effect, packet.delivery) {
        (PacketEffect::Damage(_), Delivery::OverTime { seconds }) if seconds != 2.5 => {
            Some((seconds, on(&malzahar, &packet.amount)))
        }
        _ => None,
    });
    let (seconds, dealt) = zone.expect("the zone under the beam");
    // 15% of the health over 5 s: the 2.5 s of the beam and one more to walk out.
    assert_eq!(seconds, 3.5);
    close(dealt, 0.15 * target().health * 3.5 / 5.0);
}

#[test]
fn reksai_comes_up_under_whoever_is_beside_her() {
    let reksai = made("RekSai");
    // Not from the 1650 units within which she feels steps from under the ground.
    let up = &reksai.abilities[3];
    close(cast(&reksai, up)[1], 30.0);
    assert_eq!(up.range, 220.0);
}
