//! Points taken off each hit that lands.

mod common;

use combat::{Aim, Effect, Packet, PacketEffect, Rule};
use common::{at_11, close, fighter};
use fighters::Person;

#[test]
fn a_raised_shield_takes_points_off_each_hit() {
    // Eclipse at rank 5: 24 off each hit of the next three seconds.
    let leona = fighter(&Person { ranks: Some([1, 5, 3, 2]), ..at_11("Leona") }, &[]);
    let guard = |packet: &&Packet| matches!(packet.effect, PacketEffect::Guard { .. });
    let packet = leona.abilities[1].packets.iter().find(guard).expect("it takes points off");
    let PacketEffect::Guard { hits, seconds, .. } = packet.effect else { return };
    assert_eq!((packet.aim, seconds), (Aim::Caster, 3.0));
    assert!(hits >= 50.0, "every hit of the three seconds, not the first {hits}");
    close(packet.amount.flat, 24.0);
}

#[test]
fn those_that_never_stop_are_still_there() {
    for (champion, least) in [("Fizz", 4.0), ("Amumu", 9.0)] {
        let made = fighter(&at_11(champion), &[]);
        let flat = made.effects.iter().find_map(|effect| match effect {
            Effect::Rule(Rule::Block { flat, at_most }) => Some((flat.flat, *at_most)),
            _ => None,
        });
        let (flat, most) = flat.expect(champion);
        assert!(flat >= least && most == 0.5, "{champion}: {flat} up to {most}");
    }
}
