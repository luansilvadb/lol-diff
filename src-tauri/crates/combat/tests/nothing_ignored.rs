//! Every field of the public types changes the result of some fight: a number the simulator takes
//! and does not use would make two different items look the same.

mod common;

use combat::{
    Ability, Aim, AllyPick, Channel, Effect, Event, PacketEffect, Recast, Shared, Stats, Tag,
    Tuning,
};
use common::coverage::{all_matter, all_matter_in, bruiser, duel, evened, mine, pairs, wide, Case};
use common::dummy::{dearer, instant_bolt, packet};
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
        even_crits => evened(),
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

fn wait_with(effect: &mut Effect, group: u32) {
    if let Effect::Triggered { does, .. } = effect {
        does.waits_with = Some(group);
    }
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
    let leaping = {
        let mut case = duel();
        case.0[0].abilities[0].dash = 400.0;
        // Losing, or there would be nothing to get away from.
        case.0[0].current_health = Some(700.0);
        case.1[0].stats.health *= 2.0;
        case
    };
    let on_hitter = {
        let mut case = duel();
        case.0[0] = common::dummy::with(
            bruiser(),
            combat::Effect::OnHit(combat::Strike::new(
                combat::DamageType::True,
                combat::Formula::flat(60.0),
            )),
        );
        case
    };
    // Two that go off by themselves, one of them ready to share its wait.
    let twins = {
        let mut case = duel();
        let does = Box::new(instant_bolt(150.0, 6.0));
        let every = Effect::Triggered {
            on: Event::Every,
            when: Vec::new(),
            does,
        };
        case.0[0].effects = vec![every.clone(), every];
        wait_with(&mut case.0[0].effects[0], 7);
        case
    };
    let mut slow = flying.clone();
    slow.0[0].abilities[0].cast_time = 2.0;
    let cases = fields!(Ability:
        cooldown => ability("cooldown", &base, |a| a.cooldown = 2.0),
        charges => ability("charges", &base, |a| a.charges = 3),
        charge_wait => {
            let mut held = base.clone();
            held.0[0].abilities[0].charges = 3;
            ability("charge wait", &held, |a| a.charge_wait = 5.0)
        },
        mana_cost => ability("mana cost", &base, |a| a.mana_cost = 0.0),
        mana_first => ability("mana paid once", &base, |a| a.mana_first = 1000.0),
        growth => ability("a growing cost", &base, |a| a.growth = dearer()),
        cast_time => ability("cast time", &base, |a| a.cast_time = 2.0),
        channeled => ability("channeled", &base, |a| a.channeled.after = 2.0),
        held => {
            let mut seen = base.clone();
            (seen.0[0].abilities[0].aimed, seen.0[0].abilities[0].cast_time) = (true, 1.0);
            ability("held", &seen, |a| a.held = 1.0)
        },
        rooted => ability("rooted", &slow, |a| a.rooted = 2.0),
        range => ability("range", &far, |a| a.range = 900.0),
        projectile_speed => ability("projectile", &base, |a| a.projectile_speed = 200.0),
        shape => ability("shape", &pairs(), |a| a.shape = wide()),
        packets => ability("packets", &base, |a| a.packets.push(hurt(combat::DamageType::True, 100.0))),
        controls => ability("controls", &base, |a| a.controls.push(combat::Control {
            kind: combat::ControlKind::Stun,
            seconds: 1.0,
        })),
        slows => ability("slows", &base, |a| a.slows.push(combat::Slow { share: 0.6, seconds: 2.0 })),
        dash_needs_enemy => ability("dash only at an enemy", &leaping, |a| a.dash_needs_enemy = true),
        lands_after => ability("lands after", &flying, |a| a.lands_after = 1.5),
        dash => ability("dash", &far, |a| a.dash = 500.0),
        on_hit => ability("on hit", &on_hitter, |a| a.on_hit = 1.0),
        resets_attack => ability("attack reset", &base, |a| a.resets_attack = true),
        life_steal => ability("life steal of a key", &common::cases::thief(), |a| a.life_steal = 1.0),
        gives_back => ability("gives back", &base, |a| a.gives_back = Some(common::cases::kept())),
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
        heals_on_hit => ability("heals on hit", &common::cases::drinking(flying.clone()), |a| a.heals_on_hit = true),
        needs => ability("needs", &base, |a| a.needs = Some(Tag::Poisoned)),
        theft => common::coverage::stolen(&base),
        waits_with => mine("waits with", &twins, |f| wait_with(&mut f.effects[1], 7)),
        per_target => common::coverage::apart(),
        shared => ability("shared", &guarded, |a| a.shared = Some(Shared {
            group: 1,
            seconds: 5.0,
            share: 0.2,
        })),
    );
    let proofs = cases.into_iter().map(|(_, proof)| proof);
    let (leaving, staying): (Vec<_>, Vec<_>) =
        proofs.partition(|(name, ..)| name == "dash only at an enemy");
    all_matter(&staying);
    // Whether a dash gets someone out only tells where people do get out.
    all_matter_in(&Tuning::default(), &leaving);
}
