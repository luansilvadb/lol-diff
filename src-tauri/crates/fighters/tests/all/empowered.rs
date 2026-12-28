use combat::{BoostStat, Effect, Packet, PacketEffect, Rule};

use super::common;

// An empowered key is built from two parts, its blow and its repeat: two rules for one count would
// land the blow twice.
#[test]
fn an_empowered_key_is_one_count() {
    for (champion, every) in [("Pantheon", 5), ("Rengar", 4), ("Seraphine", 2)] {
        let made = common::fighter(&common::at_11(champion), &[]);
        let counts = |effect: &&Effect| matches!(effect, Effect::EveryNth { every: found, .. } if *found == every);
        assert_eq!(made.effects.iter().filter(counts).count(), 1, "{champion}: {:?}", made.effects);
    }
}

#[test]
fn an_empowered_count_that_is_kept_comes_ready_once() {
    let made = common::fighter(&common::at_11("Pantheon"), &[]);
    let ready = |effect: &&Effect| matches!(effect, Effect::Rule(Rule::ComesCounted { .. }));
    assert_eq!(made.effects.iter().filter(ready).count(), 1, "{:?}", made.effects);
}


#[test]
fn udyr_s_awakened_shell_steals_twice_as_much_life() {
    let udyr = common::fighter(&common::person("Udyr", 16), &["Warmog's Armor"]);
    let steals = |packets: &[Packet]| {
        let life = |p: &&Packet| matches!(p.effect, PacketEffect::Boost { stat: BoostStat::LifeSteal, .. });
        packets.iter().find(life).map(|p| (p.effect, p.amount.clone()))
    };
    // The key gives the plain share and the awakened one only what is past it: the same again.
    let plain = steals(&udyr.abilities[1].packets);
    let awakened = common::triggered(&udyr).find_map(|(.., does)| steals(&does.packets));
    assert!(plain.is_some());
    assert_eq!(awakened, plain);
}
