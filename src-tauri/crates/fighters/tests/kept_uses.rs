//! What a champion's uses have counted is kept, a charge it walks through does not stop it, and a
//! heal grows with each champion hit.

mod common;

use combat::{Counted, Delivery, Effect, Fighter, PacketEffect, Rule};
use common::{at_11, close, fighter, triggered};
use fighters::Person;

const E: usize = 2;

/// All the plague heals when it is over.
fn plague_heal(made: &Fighter) -> f64 {
    // It hurts, and heals him by that, over the four seconds it takes.
    let slow = |packet: &combat::Packet| matches!(packet.delivery, Delivery::OverTime { seconds } if seconds == 4.0);
    let (.., does) = triggered(made).find(|(.., does)| does.packets.iter().any(slow)).expect("the plague ends");
    let heals = does.packets.iter().filter(|packet| matches!(packet.effect, PacketEffect::Heal));
    heals.map(|packet| fighters::worth(&packet.amount, &made.stats, &made.stats)).sum()
}

#[test]
fn what_he_has_counted_is_kept_and_his_pool_of_blood_does_not_stop_him() {
    let vladimir = fighter(&at_11("Vladimir"), &[]);
    let banked = Effect::Rule(Rule::ComesCounted { counted: Counted::ability(0), already: 0.5 });
    assert!(vladimir.effects.contains(&banked));
    // He walks and uses the pool while it charges: none of that second is taken from him.
    assert_eq!(vladimir.abilities[E].cast_time, 0.0);
}

#[test]
fn each_champion_past_the_first_heals_him_once_more() {
    let duel = fighter(&at_11("Vladimir"), &[]);
    let fight = fighter(&Person { alone: false, ..at_11("Vladimir") }, &[]);
    // Two in five of the heal for each one more, and one and a half of those hit.
    close(plague_heal(&fight), 1.6 * plague_heal(&duel));
}
