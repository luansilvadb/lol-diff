//! What strikes critically without being the attack itself: what comes with each attack, and the
//! attacks a piece forces to. Turrets of 100 attack damage, each sum made by hand.

use combat::{Against, Aim, DamageType, Delivery, Effect, Fighter, Formula, Packet, PacketEffect, Strike};

use crate::common::dummy::{caster, dealt, dummy, near, packet, turret, versus, with};

/// What `mine` does to a dummy that takes 30% off critical strikes.
fn into_a_cut(mine: &Fighter) -> f64 {
    let cut = Effect::Reduce { share: 0.3, against: Against::Criticals };
    versus(mine, &with(dummy(), cut)).mine[0].damage_dealt
}

#[test]
fn a_cut_on_critical_strikes_takes_from_an_on_hit_that_strikes_critically() {
    let carrying = |crit| {
        let mut mine = turret();
        mine.stats.crit_chance = 1.0;
        with(mine, Effect::OnHit(Strike { kind: DamageType::True, damage: Formula::flat(50.0), crit }))
    };
    // 30 attacks, all of them critical: 200 and, with each, 50 that is 100 when it strikes too.
    near(dealt(&carrying(true)), 30.0 * 300.0, 1.0);
    near(into_a_cut(&carrying(true)), 30.0 * 0.7 * 300.0, 1.0);
    // One that cannot strike critically is left whole.
    near(into_a_cut(&carrying(false)), 30.0 * (0.7 * 200.0 + 50.0), 1.0);
}

#[test]
fn a_forced_critical_strike_is_a_share_of_the_whole_of_one() {
    let loaded = |critical| {
        let mut mine = caster(10.0, Vec::new());
        mine.stats.crit_damage = critical;
        let forced = packet(PacketEffect::Crit { true_bonus: 0.0 }, 0.8, Aim::Enemy);
        mine.abilities[0].packets = vec![Packet { delivery: Delivery::NextAttacks { attacks: 3.0 }, ..forced }];
        mine
    };
    // Three casts of three attacks: 160 in the place of 100, and 184 where a critical one does 230%.
    near(dealt(&loaded(2.0)) - dealt(&turret()), 9.0 * 60.0, 1.0);
    near(dealt(&loaded(2.3)) - dealt(&turret()), 9.0 * 84.0, 1.0);
    // The cut takes its part of the whole forced strike: 112 are left of the 160.
    near(into_a_cut(&loaded(2.0)) - dealt(&turret()), 9.0 * 12.0, 1.0);
}

#[test]
fn a_cut_takes_from_as_many_attacks_as_crit_where_none_of_them_is_bigger() {
    let mut mine = turret();
    mine.stats.crit_chance = 0.5;
    mine.stats.even_crits = true;
    // 30 attacks of 150, as many as with critical strikes that do hit harder.
    near(dealt(&mine), 30.0 * 150.0, 1.0);
    // Half of them are critical ones, no bigger than the rest: 30% of 225, not of 300.
    near(into_a_cut(&mine), 30.0 * (150.0 - 0.3 * 75.0), 1.0);
    // Forcing one gives nothing where it is no bigger than the others.
    let mut forced = caster(10.0, Vec::new());
    forced.stats.even_crits = true;
    let strike = packet(PacketEffect::Crit { true_bonus: 0.0 }, 0.8, Aim::Enemy);
    forced.abilities[0].packets = vec![Packet { delivery: Delivery::NextAttacks { attacks: 3.0 }, ..strike }];
    near(dealt(&forced), dealt(&turret()), 1.0);
}
