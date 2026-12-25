//! Temporary raises of the caster's or an ally's stats, and cuts of the enemy's.

mod common;

use combat::{Aim, AllyPick, BoostStat, Formula, PacketEffect, Resist, Scope, Stat};
use common::dummy::{caster, dealt, dummy, near, packet, turret, versus};

fn boost(stat: BoostStat, amount: f64, seconds: f64, aim: Aim) -> combat::Packet {
    packet(PacketEffect::Boost { stat, seconds }, amount, aim)
}

#[test]
fn attack_damage_and_speed_last_for_their_time() {
    // One use at once and one every 10 seconds after: 4 uses, 20 seconds under the boost.
    let raised = |stat, amount| {
        let mut mine = caster(10.0, vec![boost(stat, amount, 5.0, Aim::Caster)]);
        // Bonus attack speed multiplies the ratio, so make it the whole rate.
        mine.stats.attack_speed_ratio = 1.0;
        dealt(&mine)
    };
    near(raised(BoostStat::AttackDamage, 100.0), 5000.0, 100.0);
    near(raised(BoostStat::AttackSpeed, 1.0), 5000.0, 100.0);
}

#[test]
fn an_ally_takes_the_boost_and_hits_harder() {
    let helper = caster(
        10.0,
        vec![boost(
            BoostStat::AttackDamage,
            100.0,
            100.0,
            Aim::Ally(AllyPick::Strongest),
        )],
    );
    let mut carry = turret();
    carry.stats.base_attack_damage = 200.0;
    let outcome = common::fight(combat::Scene::TeamFight, &[helper, carry], &[dummy()]);
    // Less the second or so the carry spends walking into range.
    near(outcome.mine[1].damage_dealt, 9000.0 - 300.0, 100.0);
}

#[test]
fn resistances_and_damage_reduction_cut_what_arrives() {
    let taken = |stat, amount| {
        let mut victim = caster(1000.0, vec![boost(stat, amount, 100.0, Aim::Caster)]);
        victim.stats.health = 1.0e6;
        victim.stats.base_attack_damage = 0.0;
        let outcome = versus(&turret(), &victim);
        outcome.mine[0].damage_dealt
    };
    near(taken(BoostStat::Armor, 100.0), 1500.0, 40.0);
    near(taken(BoostStat::DamageReduction, 0.5), 1500.0, 40.0);
    near(taken(BoostStat::MagicResist, 100.0), 3000.0, 1.0);
}

#[test]
fn an_ability_can_cut_the_enemy_resistance_for_a_while() {
    let mut armored = dummy();
    armored.stats.armor = 100.0;
    let cut = PacketEffect::Reduction {
        stat: Resist::Armor,
        seconds: 100.0,
    };
    let shredder = caster(1000.0, vec![packet(cut, 0.5, Aim::Enemy)]);
    // 30 attacks against 50 armor instead of 100.
    near(
        versus(&shredder, &armored).mine[0].damage_dealt,
        2000.0,
        80.0,
    );
}

#[test]
fn formulas_read_the_target_and_keep_their_bounds() {
    let cast = |formula: Formula| {
        let mut bolt = common::dummy::instant_bolt(0.0, 5.0);
        bolt.packets[0].amount = formula;
        let mut mine = turret();
        mine.stats.ability_power = 100.0;
        mine.abilities = vec![bolt];
        dealt(&mine) - 3000.0
    };
    let health = |coef| Formula::default().plus_target(Stat::Health, Scope::Total, coef);
    near(cast(health(1.0e-4)), 700.0, 5.0);
    let mut capped = health(1.0e-4);
    capped.ceiling = Some(50.0);
    near(cast(capped), 350.0, 5.0);
    let mut floored = health(1.0e-6);
    floored.floor = Some(200.0);
    near(cast(floored), 1400.0, 10.0);
    // A share of the target's health per point of ability power.
    let mut per_power = health(1.0e-6);
    per_power.terms[0].times = Some((Stat::AbilityPower, Scope::Total, false));
    near(cast(per_power), 700.0, 5.0);
    // Nothing is missing on a fresh target and little by the end: a tenth of it stays small.
    let missing = cast(Formula::default().plus_target(Stat::MissingHealth, Scope::Total, 0.1));
    assert!((100.0..3000.0).contains(&missing), "{missing}");
}
