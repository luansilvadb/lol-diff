//! What makes the next few hits do less, which is not a shield. A turret attacks once a second for
//! 100, 30 times in a fight.

mod common;

use combat::{Aim, Fighter, PacketEffect};
use common::dummy::{caster, near, packet, turret, versus};

/// Damage `foe` does to someone who guards itself at once and never again.
fn taken(foe: &Fighter, hits: f64, less: f64, seconds: f64) -> f64 {
    let guard = PacketEffect::Guard {
        hits,
        seconds,
        at_most: 1.0,
    };
    let mut mine = caster(1000.0, vec![packet(guard, less, Aim::Caster)]);
    mine.stats.health = 1.0e6;
    versus(&mine, foe).theirs[0].damage_dealt
}

#[test]
fn a_guard_spares_the_next_hits_and_no_more() {
    let mut foe = turret();
    foe.stats.health = 1.0e6;
    let whole = taken(&foe, 0.0, 0.0, 1.0);
    // 30 off each of the next three.
    near(whole - taken(&foe, 3.0, 30.0, 60.0), 90.0, 1.0);
    // No hit does less than nothing.
    near(whole - taken(&foe, 3.0, 500.0, 60.0), 300.0, 1.0);
    // Nor one with a limit less than what the limit leaves.
    let half = PacketEffect::Guard {
        hits: 3.0,
        seconds: 60.0,
        at_most: 0.5,
    };
    let mut mine = caster(1000.0, vec![packet(half, 500.0, Aim::Caster)]);
    mine.stats.health = 1.0e6;
    near(
        whole - versus(&mine, &foe).theirs[0].damage_dealt,
        150.0,
        1.0,
    );
    // Only one lands in time.
    let late = whole - taken(&foe, 3.0, 30.0, 1.0);
    assert!((15.0..=45.0).contains(&late), "{late:.0}");
}

#[test]
fn many_small_hits_go_through_a_guard_and_not_through_a_shield() {
    let mut quick = turret();
    quick.stats.health = 1.0e6;
    (quick.stats.base_attack_damage, quick.stats.attack_speed) = (25.0, 2.0);
    let whole = taken(&quick, 0.0, 0.0, 1.0);
    near(whole - taken(&quick, 3.0, 30.0, 60.0), 75.0, 1.0);
}
