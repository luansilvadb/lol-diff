//! What 1000 gold of plain components is worth in the three scenes, beside a few effects: on average
//! over many fights, and to four roles. Run in release:
//! `cargo test --release -p combat --test value_report -- --ignored --nocapture`

mod common;

use combat::{
    simulate, Ability, Aim, AllyPick, Counted, Effect, Event, Fighter, PacketEffect, Scene, Shape,
    Slow,
};
use common::criteria::{matches, SITUATIONS};
use common::dummy::packet;
use common::profiles::{
    assassin, bruiser, five, mage, marksman, protector, ARMOR, DAMAGE, HEALTH, POWER, RESIST,
    SPEED, TEMPO,
};
use common::Purchase;

type Sides = (Vec<Fighter>, Vec<Fighter>);

/// The scenes of one role, with the role first on my side.
fn scenes(role: usize) -> [(Scene, Sides); 3] {
    let alone = [marksman, mage, bruiser, protector][role]();
    // Marksman and protector share a lane; the others are alone in theirs.
    let lane = match role {
        0 => vec![marksman(), protector()],
        3 => vec![protector(), marksman()],
        _ => vec![alone.clone()],
    };
    let mut team = five();
    team.swap(0, role);
    [
        (Scene::Lane, (lane.clone(), lane)),
        (Scene::Encounter, (vec![alone], vec![assassin()])),
        (Scene::TeamFight, (team, five())),
    ]
}

/// 300 health to every ally within 550 of a spot, two and a half seconds after it is chosen, once
/// every minute and a half.
const AREA_HEAL: Purchase = ("area heal", |f| {
    f.abilities.push(Ability {
        cooldown: 90.0,
        range: 5500.0,
        width: 550.0,
        shape: Shape::Area { targets: 5.0 },
        lands_after: 2.5,
        packets: vec![packet(PacketEffect::Heal, 300.0, Aim::Ally(AllyPick::All))],
        ..Ability::default()
    });
});

/// An attack that slows by 30% for three seconds, once every fifteen.
const SLOW: Purchase = ("slow", |f| {
    let does = Ability {
        cooldown: 15.0,
        slows: vec![Slow {
            share: 0.3,
            seconds: 3.0,
        }],
        ..Ability::default()
    };
    f.effects.push(Effect::Triggered {
        on: Event::Counted(Counted::ATTACKS),
        when: Vec::new(),
        does: Box::new(does),
    });
});

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn a_thousand_gold() {
    let roles = ["marksman", "mage", "bruiser", "protector"];
    for (role, name) in roles.iter().enumerate() {
        let damage: Purchase = [DAMAGE, POWER, DAMAGE, POWER][role];
        for (scene, (mine, theirs)) in scenes(role) {
            let margin = |mine: &[Fighter]| {
                simulate(scene, mine, &theirs).map_or(f64::NAN, |outcome| outcome.margin)
            };
            let before = margin(&mine);
            let bought = [HEALTH, ARMOR, RESIST, damage, TEMPO, SPEED, AREA_HEAL, SLOW];
            let worth = bought.map(|(what, buy)| {
                let mut mine = mine.clone();
                buy(&mut mine[0]);
                format!("{what} {:+.2}", margin(&mine) - before)
            });
            println!(
                "{name:9} {:10} margin {before:+6.2} | {}",
                format!("{scene:?}"),
                worth.join(", ")
            );
        }
    }
}

/// The mean over 300 fights of each kind, the thing on one fighter.
#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn over_many_fights() {
    let bought = [
        HEALTH, ARMOR, RESIST, DAMAGE, POWER, TEMPO, SPEED, AREA_HEAL, SLOW,
    ];
    for (scene, size) in SITUATIONS {
        let fights = matches(31, size, 300);
        let worth = bought.map(|(what, buy)| {
            let gains = fights.iter().filter_map(|(mine, theirs)| {
                let mut with = mine.clone();
                buy(&mut with[0]);
                let margin = |mine: &[Fighter]| simulate(scene, mine, theirs).map(|o| o.margin);
                Some(margin(&with).ok()? - margin(mine).ok()?)
            });
            format!("{what} {:+.2}", gains.sum::<f64>() / fights.len() as f64)
        });
        println!(
            "{:14} {}",
            format!("{scene:?} {size}v{size}"),
            worth.join(", ")
        );
    }
}
