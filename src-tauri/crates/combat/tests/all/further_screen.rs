use combat::{
    simulate, Ability, Aim, AllyPick, BoostStat, Counted, DamageType, Delivery, Effect, Fighter, Formula, Packet,
    PacketEffect, Rule, Scene, Shape, Stats, Strike,
};

fn attack(with_count: bool) -> Fighter {
    let mut fighter = Fighter {
        stats: Stats { health: 100_000.0, attack_speed: 0.0, ..Stats::default() },
        abilities: vec![Ability {
            cooldown: 3.0,
            cast_time: 0.0,
            range: 1200.0,
            projectile_speed: 1500.0,
            shape: Shape::Area { targets: 3.0 },
            packets: vec![Packet {
                effect: PacketEffect::Damage(DamageType::True),
                amount: Formula::flat(10.0),
                delivery: Delivery::Instant,
                aim: Aim::Enemy,
                crit: false,
            }],
            ..Ability::default()
        }],
        ..Fighter::default()
    };
    if with_count {
        fighter.effects = vec![
            Effect::Rule(Rule::HitsMore { abilities: Counted::ability(0).abilities, hits: 3.0 }),
            Effect::EveryNth {
                counted: Counted::ability(0),
                every: 3,
                per_target: true,
                hits: vec![Strike::new(DamageType::True, Formula::flat(90.0))],
                per_stack: Vec::new(),
                crowd: Default::default(),
            },
        ];
    }
    fighter
}

fn defender(screen: bool) -> Fighter {
    let ability = screen.then(|| Ability {
        cooldown: 60.0,
        cast_time: 0.0,
        range: 1000.0,
        packets: vec![Packet {
            effect: PacketEffect::Boost { stat: BoostStat::DamageReduction, seconds: 30.0 },
            amount: Formula::flat(0.25),
            delivery: Delivery::Instant,
            aim: Aim::Ally(AllyPick::All),
            crit: false,
        }],
        ..Ability::default()
    });
    let mut fighter = Fighter { stats: Stats { health: 100_000.0, attack_speed: 0.0, ..Stats::default() }, ..Fighter::default() };
    fighter.abilities.extend(ability);
    fighter
}

fn dealt(with_count: bool, screened: bool) -> f64 {
    let enemy = [defender(screened), defender(false), defender(false)];
    simulate(Scene::TeamFight, &[attack(with_count)], &enemy).expect("fight").mine[0].damage_dealt
}

#[test]
fn extra_hits_from_a_projectile_count_still_go_through_ally_protection() {
    let extra = dealt(true, false) - dealt(false, false);
    let protected = dealt(true, true) - dealt(false, true);
    assert!(extra > 0.0, "the counted hits should add damage: {extra}");
    assert!(protected > 0.0 && protected < extra * 0.9, "protected {protected}, open {extra}");
}
