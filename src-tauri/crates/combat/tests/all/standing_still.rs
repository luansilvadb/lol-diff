//! A key that is charged and channeled keeps its caster still once, not once for each.

use combat::{Channeled, DamageType, Fighter};

use crate::common;
use crate::common::body;
use crate::common::dummy::{all_of, near};

/// A walker whose one key, two seconds in the making, shoots from far off every `cooldown` seconds.
fn caster(cooldown: f64) -> Fighter {
    let mut fighter = body(1.0e6);
    fighter.stats.attack_range = 1000.0;
    fighter.stats.move_speed = 340.0;
    let mut ability = common::bolt(DamageType::True, 100.0, cooldown, 1000.0);
    (ability.cast_time, ability.aimed, ability.width) = (2.0, true, 120.0);
    fighter.abilities = vec![ability];
    fighter
}

/// What a sniper's shots, which can be walked out of, do to one at a key held like this.
fn taken(rooted: f64, stands: bool) -> f64 {
    let mut sniper = caster(1.0);
    sniper.abilities[0].cast_time = 0.5;
    let mut target = caster(10.0);
    target.abilities[0].rooted = rooted;
    // It runs for two more seconds once cast.
    target.abilities[0].channeled = Channeled {
        after: 2.0,
        stands,
        breaks: false,
        tethers: false,
        at_end: false,
    };
    all_of(&[sniper], &[target]).mine[0].damage_dealt
}

#[test]
fn a_key_that_charges_and_channels_is_stood_still_for_the_longer_only() {
    let free = taken(0.0, false);
    let (charge, channel) = (taken(2.0, false), taken(0.0, true));
    assert!(charge > 1.02 * free, "{charge:.1} of {free:.1}");
    assert!(channel > 1.02 * charge, "{channel:.1} of {charge:.1}");
    // The two seconds of the charge are among the four of the channel.
    near(taken(2.0, true), channel, 1.0e-9);
}
