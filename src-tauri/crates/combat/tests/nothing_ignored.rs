//! Every field of the public types changes the result of some fight: a number the simulator takes
//! and does not use would make two different items look the same.

mod common;

use combat::{Ability, Aim, AllyPick, Channel, PacketEffect, Recast, Shared, Stats};
use common::coverage::{all_matter, bruiser, duel, mine, pairs, wide, Case};
use common::dummy::{instant_bolt, packet};
use common::hurt;

#[test]
fn every_stat_matters() {
    let base = duel();
    let stat =
        |name: &str, change: fn(&mut Stats)| mine(name, &base, move |f| change(&mut f.stats));
    // What a fight needs before the stat can show.
    let starved = {
        let mut case = duel();
        case.0[0].current_mana = Some(30.0);
        case
    };
    let cases = fields!(Stats:
        health => stat("health", |s| s.health += 500.0),
        armor => stat("armor", |s| s.armor += 50.0),
        magic_resist => stat("magic resist", |s| s.magic_resist += 50.0),
        base_attack_damage => stat("base ad", |s| s.base_attack_damage += 30.0),
        bonus_attack_damage => stat("bonus ad", |s| s.bonus_attack_damage += 30.0),
        ability_power => stat("ap", |s| s.ability_power += 100.0),
        attack_speed => stat("as", |s| s.attack_speed += 0.3),
        attack_speed_ratio => stat("ratio", |s| s.attack_speed_ratio = 1.4),
        crit_chance => stat("crit", |s| s.crit_chance += 0.3),
        crit_damage => stat("crit damage", |s| s.crit_damage = 2.5),
        ability_haste => stat("haste", |s| s.ability_haste += 40.0),
        lethality => stat("lethality", |s| s.lethality += 20.0),
        armor_pen => stat("armor pen", |s| s.armor_pen += 0.3),
        magic_pen_flat => stat("flat magic pen", |s| s.magic_pen_flat += 20.0),
        magic_pen => stat("magic pen", |s| s.magic_pen += 0.3),
        life_steal => stat("life steal", |s| s.life_steal += 0.2),
        omnivamp => stat("omnivamp", |s| s.omnivamp += 0.2),
        tenacity => stat("tenacity", |s| s.tenacity = 0.6),
        slow_resist => stat("slow resist", |s| s.slow_resist = 0.9),
        move_speed => stat("move speed", |s| s.move_speed += 80.0),
        attack_range => stat("range", |s| s.attack_range += 200.0),
        mana => mine("mana", &base, |f| f.stats.mana += 600.0),
        mana_per_5 => mine("mana regen", &starved, |f| f.stats.mana_per_5 += 150.0),
        health_per_5 => stat("health regen", |s| s.health_per_5 += 80.0),
        heal_shield_power => stat("heal power", |s| s.heal_shield_power += 0.5),
        healing_received => stat("healing", |s| s.healing_received += 1.0),
        base_health => stat("base health", |s| s.base_health += 800.0),
        base_armor => stat("base armor", |s| s.base_armor += 40.0),
        base_magic_resist => stat("base mr", |s| s.base_magic_resist += 40.0),
        base_mana => stat("base mana", |s| s.base_mana += 200.0),
        base_move_speed => stat("base ms", |s| s.base_move_speed += 100.0),
        bonus_attack_speed => stat("bonus as", |s| s.bonus_attack_speed += 0.5),
    );
    all_matter(&cases.into_iter().map(|(_, c)| c).collect::<Vec<_>>());
}

/// A change to the ability that deals my damage.
fn ability(name: &str, base: &Case, change: impl Fn(&mut Ability)) -> common::coverage::Proof {
    mine(name, base, |f| change(&mut f.abilities[0]))
}

#[test]
fn every_field_of_an_ability_matters() {
    let base = duel();
    let flying = {
        let mut case = duel();
        case.0[0].abilities[0].aimed = true;
        case
    };
    // Two allies who protect the whole team with the same thing, one of them marked so already.
    let guarded = {
        let mut case = pairs();
        let mut ability = instant_bolt(0.0, 6.0);
        ability.packets = vec![packet(
            PacketEffect::Shield {
                seconds: 3.0,
                magic_only: false,
            },
            200.0,
            Aim::Ally(AllyPick::All),
        )];
        for (fighter, shared) in case.0.iter_mut().zip([None, Some(5.0)]) {
            ability.shared = shared.map(|seconds| Shared {
                group: 1,
                seconds,
                share: 0.2,
            });
            fighter.abilities.insert(0, ability.clone());
        }
        case
    };
    // A far enemy that does not come closer: only reach gets to it.
    let far = {
        let mut case = duel();
        case.0[0].abilities[0].range = 100.0;
        case
    };
    let on_hitter = {
        let mut case = duel();
        case.0[0] = common::dummy::with(
            bruiser(),
            combat::Effect::OnHit {
                kind: combat::DamageType::True,
                damage: combat::Formula::flat(60.0),
            },
        );
        case
    };
    let cases = fields!(Ability:
        cooldown => ability("cooldown", &base, |a| a.cooldown = 2.0),
        charges => ability("charges", &base, |a| a.charges = 3),
        mana_cost => ability("mana cost", &base, |a| a.mana_cost = 0.0),
        cast_time => ability("cast time", &base, |a| a.cast_time = 2.0),
        range => ability("range", &far, |a| a.range = 900.0),
        projectile_speed => ability("projectile", &base, |a| a.projectile_speed = 200.0),
        shape => ability("shape", &pairs(), |a| a.shape = wide()),
        packets => ability("packets", &base, |a| a.packets.push(hurt(combat::DamageType::True, 100.0))),
        controls => ability("controls", &base, |a| a.controls.push(combat::Control {
            kind: combat::ControlKind::Stun,
            seconds: 1.0,
        })),
        slows => ability("slows", &base, |a| a.slows.push(combat::Slow { share: 0.6, seconds: 2.0 })),
        dash => ability("dash", &far, |a| a.dash = 500.0),
        on_hit => ability("on hit", &on_hitter, |a| a.on_hit = 1.0),
        resets_attack => ability("attack reset", &base, |a| a.resets_attack = true),
        recast => ability("recast", &base, |a| a.recast = Some(Recast {
            times: 2,
            packets: vec![hurt(combat::DamageType::True, 60.0)],
        })),
        channel => ability("channel", &base, |a| a.channel = Some(Channel {
            seconds: 3.0,
            per_second: 3.0,
            on_hit: 0.0,
            replaces_attacks: false,
        })),
        aimed => ability("aimed", &base, |a| a.aimed = true),
        width => ability("width", &flying, |a| a.width = 400.0),
        shared => ability("shared", &guarded, |a| a.shared = Some(Shared {
            group: 1,
            seconds: 5.0,
            share: 0.2,
        })),
    );
    all_matter(&cases.into_iter().map(|(_, c)| c).collect::<Vec<_>>());
}

#[test]
fn every_field_of_a_channel_and_a_recast_matters() {
    let mut base = duel();
    base.0[0] = common::dummy::with(
        bruiser(),
        combat::Effect::OnHit {
            kind: combat::DamageType::True,
            damage: combat::Formula::flat(60.0),
        },
    );
    base.0[0].abilities[0] = instant_bolt(20.0, 8.0);
    base.0[0].abilities[0].channel = Some(Channel {
        seconds: 2.0,
        per_second: 3.0,
        on_hit: 0.0,
        replaces_attacks: false,
    });
    base.0[0].abilities[0].recast = Some(Recast {
        times: 1,
        packets: vec![hurt(combat::DamageType::True, 20.0)],
    });
    let channel = |name: &str, change: fn(&mut Channel)| {
        ability(name, &base, move |a| {
            if let Some(channel) = &mut a.channel {
                change(channel);
            }
        })
    };
    let recast = |name: &str, change: fn(&mut Recast)| {
        ability(name, &base, move |a| {
            if let Some(recast) = &mut a.recast {
                change(recast);
            }
        })
    };
    all_matter(&[
        channel("seconds", |c| c.seconds = 6.0),
        channel("per second", |c| c.per_second = 8.0),
        channel("on hit", |c| c.on_hit = 1.0),
        channel("replaces attacks", |c| c.replaces_attacks = true),
        recast("times", |r| r.times = 4),
        recast("recast packets", |r| {
            r.packets.push(hurt(combat::DamageType::True, 100.0))
        }),
    ]);
}
