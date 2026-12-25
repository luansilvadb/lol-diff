//! The principle behind the packets that change how much a fighter lasts: temporary health,
//! weakened shields, wounds, damage put off, and boosts aimed at an enemy.

mod common;

use combat::{
    Aim, BoostStat, DamageType, Effect, Fighter, Formula, Packet, PacketEffect, Resist, Rule,
    Scene, Scope, Stat,
};
use common::dummy::{caster, dummy, near, packet, turret, versus, with};
use common::{body, fight, hurt};

/// A victim of 1000 health that uses `packets` on itself every `cooldown` seconds.
fn victim(cooldown: f64, packets: Vec<Packet>) -> Fighter {
    let mut fighter = caster(cooldown, packets);
    fighter.stats.health = 1000.0;
    fighter.stats.base_attack_damage = 0.0;
    fighter
}

fn survives(victim: &Fighter) -> f64 {
    versus(&turret(), victim).time_to_kill
}

#[test]
fn temporary_health_is_health_and_not_a_shield() {
    let boost = PacketEffect::Boost {
        stat: BoostStat::Health,
        seconds: 30.0,
    };
    let grown = victim(1000.0, vec![packet(boost, 500.0, Aim::Caster)]);
    near(survives(&grown) - survives(&body(1000.0)), 5.0, 0.6);
    // Weakening shields does nothing to it.
    let breaking = PacketEffect::ShieldBreak { seconds: 30.0 };
    let breaker = caster(1.0, vec![packet(breaking, 0.5, Aim::Enemy)]);
    let under = |victim: &Fighter| versus(&breaker, victim).time_to_kill;
    near(under(&grown) - under(&body(1000.0)), 5.0, 0.6);
}

#[test]
fn a_shield_break_weakens_the_shields_gained() {
    let shield = PacketEffect::Shield {
        seconds: 30.0,
        magic_only: false,
    };
    let breaking = PacketEffect::ShieldBreak { seconds: 30.0 };
    let shielded = victim(1000.0, vec![packet(shield, 500.0, Aim::Caster)]);
    let under = |packets| {
        let attacker = caster(1.0, packets);
        versus(&attacker, &shielded).time_to_kill
    };
    let plain = under(Vec::new());
    let broken = under(vec![packet(breaking, 0.5, Aim::Enemy)]);
    assert!(plain - broken > 1.5, "{plain} then {broken}");
}

#[test]
fn a_wound_cuts_the_healing_of_whom_it_lands_on() {
    let healer = victim(3.0, vec![packet(PacketEffect::Heal, 100.0, Aim::Caster)]);
    let under = |packets| versus(&caster(1.0, packets), &healer).theirs[0].damage_prevented;
    let wound = PacketEffect::Wound { seconds: 3.0 };
    let (healed, wounded) = (
        under(Vec::new()),
        under(vec![packet(wound, 0.0, Aim::Enemy)]),
    );
    assert!(wounded < 0.75 * healed, "{healed} then {wounded}");
}

#[test]
fn dropping_what_was_put_off_saves_it() {
    let defer = Effect::Rule(Rule::Defer {
        share: 0.6,
        seconds: 5.0,
    });
    let deferring = with(body(1000.0), defer.clone());
    let clear = packet(PacketEffect::ClearDeferred, 0.0, Aim::Caster);
    let clearing = with(victim(3.0, vec![clear]), defer);
    let (kept, dropped) = (survives(&deferring), survives(&clearing));
    assert!(dropped > kept + 1.0, "{kept} then {dropped}");
}

/// A boost that lasts the whole fight; aimed at an enemy it takes the stat away.
fn lasting(stat: BoostStat) -> PacketEffect {
    PacketEffect::Boost {
        stat,
        seconds: 30.0,
    }
}

#[test]
fn an_exposed_enemy_takes_more_from_everyone() {
    let exposing = |packets| {
        let team = [turret(), victim(1.0, packets)];
        fight(Scene::TeamFight, &team, &[dummy()]).mine[0].damage_dealt
    };
    let expose = packet(lasting(BoostStat::DamageReduction), 0.2, Aim::Enemy);
    // The ally that did nothing for it hits a fifth harder.
    let ratio = exposing(vec![expose]) / exposing(Vec::new());
    near(100.0 * ratio, 120.0, 2.0);
}

#[test]
fn a_weakened_enemy_deals_less() {
    let under = |packets| {
        let mut wall = victim(1.0, packets);
        wall.stats.health = 1.0e6;
        versus(&wall, &turret()).theirs[0].damage_dealt
    };
    let weaken = packet(lasting(BoostStat::Damage), 0.2, Aim::Enemy);
    let ratio = under(vec![weaken]) / under(Vec::new());
    near(100.0 * ratio, 80.0, 2.0);
}

#[test]
fn a_share_of_the_targets_armor_can_be_taken() {
    // The loss reads the target's armor; what the thief gains is a figure the caller works out.
    let strip = PacketEffect::Strip {
        stat: Resist::Armor,
        seconds: 30.0,
    };
    let mut steal = packet(strip, 0.0, Aim::Enemy);
    steal.amount = Formula::default().plus_target(Stat::Armor, Scope::Total, 0.5);
    let physical = hurt(DamageType::Physical, 100.0);
    for armor in [100.0, 300.0] {
        let mut target = dummy();
        target.stats.armor = armor;
        let dealt = |packets| versus(&caster(1.0, packets), &target).mine[0].damage_dealt;
        let ratio = dealt(vec![steal.clone(), physical.clone()]) / dealt(vec![physical.clone()]);
        // Half the armor gone: from 100 / (100 + armor) to 100 / (100 + armor / 2).
        let by_hand = (100.0 + armor) / (100.0 + 0.5 * armor);
        near(100.0 * ratio, 100.0 * by_hand, 6.0);
    }
}
