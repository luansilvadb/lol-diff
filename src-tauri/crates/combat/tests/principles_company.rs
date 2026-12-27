//! What takes an ally near its holder is nothing with none there, and what is meant for an ally who
//! fell is lost.

mod common;

use combat::{
    Ability, Aim, AllyPick, BoostStat, Condition, Contribution, Counted, Effect, Event, Fighter,
    Packet, PacketEffect,
};
use common::dummy::{all_of, packet, with};
use common::{body, melee, ranged};

/// `does` with each attack of someone who has an ally within `units`.
fn beside(holder: Fighter, units: f64, does: Packet) -> Fighter {
    let effect = Effect::Triggered {
        on: Event::Counted(Counted::ATTACKS),
        when: vec![Condition::AllyWithin(units)],
        does: Box::new(Ability {
            packets: vec![does],
            range: 5000.0,
            ..Ability::default()
        }),
    };
    with(holder, effect)
}

/// `fighter` with room for every heal there is.
fn wounded(mut fighter: Fighter) -> Fighter {
    fighter.stats.health = 1.0e6;
    fighter.current_health = Some(5.0e5);
    fighter
}

/// Someone who shoots from as far as its target does.
fn shooter(damage: f64) -> Fighter {
    ranged(1.0e6, damage, 1.0, 550.0)
}

/// What the first of `mine` heals in a whole fight.
fn healed(mine: &[Fighter]) -> f64 {
    all_of(mine, &[shooter(0.0)]).mine[0].damage_prevented
}

#[test]
fn an_ally_counts_by_how_near_it_stands() {
    let own = |units| {
        let heal = packet(PacketEffect::Heal, 10.0, Aim::Caster);
        beside(wounded(shooter(0.0)), units, heal)
    };
    let whole = healed(&[own(5000.0), shooter(0.0)]);
    assert!(whole > 200.0, "{whole:.0}");
    // Side by side, the other may still be 500 to the side.
    let abreast = healed(&[own(350.0), shooter(0.0)]) / whole;
    assert!((abreast - 0.7).abs() < 0.01, "abreast {abreast:.2}");
    // Someone at the front is some 325 units ahead of the shooters.
    let ahead = healed(&[own(350.0), melee(1.0e6, 0.0, 1.0)]) / whole;
    assert!(ahead < 0.1, "ahead {ahead:.2}");
    let either = healed(&[own(350.0), shooter(0.0), shooter(0.0)]) / whole;
    assert!(either > 1.2 * abreast, "either of two {either:.2}");
    assert_eq!(healed(&[own(5000.0)]), 0.0, "alone");
    assert_eq!(healed(&[own(5000.0), fallen()]), 0.0, "over a fallen ally");
}

#[test]
fn whoever_is_near_is_whom_it_helps() {
    let boost = PacketEffect::Boost {
        stat: BoostStat::Damage,
        seconds: 2.0,
    };
    // The strong one goes to the front, and the feeble one stays with the holder.
    let dealt = |units: f64| {
        let gives = packet(boost, 0.5, Aim::Ally(AllyPick::Strongest));
        let holder = beside(wounded(shooter(0.0)), units, gives);
        let team = [holder, melee(1.0e6, 200.0, 1.0), shooter(50.0)];
        let done = all_of(&team, &[shooter(0.0)]).mine;
        [done[1].damage_dealt, done[2].damage_dealt]
    };
    let bare = dealt(0.0);
    let gain = |units: f64| {
        let with = dealt(units);
        [with[0] / bare[0] - 1.0, with[1] / bare[1] - 1.0]
    };
    let ([strong, feeble], [far, near]) = (gain(5000.0), gain(200.0));
    assert!(
        strong > 10.0 * feeble,
        "anyone: {strong:.3} and {feeble:.3}"
    );
    assert!(near > 0.2 && far < 0.01, "within 200: {far:.3}, {near:.3}");
}

/// Heals 100 every 2 s, and stops a whole second for it.
fn healer(aims: &[Aim]) -> Fighter {
    let mut healer = wounded(shooter(100.0));
    let heals = aims
        .iter()
        .map(|aim| packet(PacketEffect::Heal, 100.0, *aim));
    healer.abilities = vec![Ability {
        cooldown: 2.0,
        cast_time: 1.0,
        range: 1000.0,
        packets: heals.collect(),
        ..Ability::default()
    }];
    healer
}

fn fallen() -> Fighter {
    let mut ally = melee(1000.0, 0.0, 1.0);
    ally.current_health = Some(0.0);
    ally
}

/// What the healer does beside `ally`, all under fire.
fn done(aims: &[Aim], ally: Fighter) -> Contribution {
    let foe = ranged(1.0e6, 100.0, 1.0, 5000.0);
    all_of(&[healer(aims), ally], &[foe]).mine[0]
}

#[test]
fn what_is_for_an_ally_who_fell_is_lost() {
    use AllyPick::*;
    let own = done(&[Aim::Caster], fallen()).damage_prevented;
    let standing = || wounded(melee(1.0, 0.0, 1.0));
    for pick in [Strongest, Weakest, Neediest, StrongestInDanger, Others] {
        let aim = Aim::Ally(pick);
        assert_eq!(done(&[aim], fallen()).damage_prevented, 0.0, "{pick:?}");
        // What the healer has of its own is no more and no less for it.
        let both = done(&[Aim::Caster, aim], fallen()).damage_prevented;
        assert!((both / own - 1.0).abs() < 1.0e-9, "{pick:?}: {both:.1}");
        let given = done(&[aim], standing()).damage_prevented;
        assert!(given > 0.9 * own, "{pick:?}: {given:.0} of {own:.0}");
    }
    // Midway through the fight it is lost from then on.
    let falls = done(&[Aim::Ally(Neediest)], body(300.0)).damage_prevented;
    assert!(falls > 0.3 * own && falls < 0.6 * own, "{falls:.0}");
}

#[test]
fn what_can_be_cast_on_oneself_is_kept() {
    use AllyPick::*;
    let own = done(&[Aim::Caster], fallen()).damage_prevented;
    for pick in [
        NeediestOrCaster,
        StrongestOrCaster,
        StrongestInDangerOrCaster,
    ] {
        let kept = done(&[Aim::Ally(pick)], fallen()).damage_prevented;
        assert!((kept / own - 1.0).abs() < 1.0e-9, "{pick:?}: {kept:.1}");
    }
    // While the ally stands, only the neediest of the three may be the caster.
    let given = |pick| {
        let team = [healer(&[Aim::Ally(pick)]), shooter(100.0)];
        all_of(&team, &[shooter(0.0)]).mine[0].damage_prevented
    };
    // An ally in full health has no use for a heal.
    assert_eq!(given(StrongestOrCaster), given(Strongest));
    assert_eq!(given(StrongestInDangerOrCaster), given(StrongestInDanger));
    assert!(given(NeediestOrCaster) > given(Neediest) + 100.0);
}

#[test]
fn nobody_stops_to_help_an_ally_who_fell() {
    let helps = [Aim::Ally(AllyPick::Neediest)];
    let mut idle = healer(&[]);
    idle.abilities.clear();
    let foe = ranged(1.0e6, 100.0, 1.0, 5000.0);
    let free = all_of(&[idle, fallen()], &[foe]).mine[0].damage_dealt;
    assert_eq!(done(&helps, fallen()).damage_dealt, free);
    let busy = done(&helps, wounded(melee(1.0, 0.0, 1.0))).damage_dealt;
    assert!(busy < 0.9 * free, "{busy:.0} of {free:.0}");
}
