//! Keystones, worked out by hand from the wiki's figures (patch 16.24).

mod common;

use combat::{Aim, BoostStat, Condition, Counted, Effect, Event, Fighter, PacketEffect};
use common::{cast, close, fighter, on, person, TEN_LEVELS};
use fighters::Person;

fn with(champion: &str, rune: u32, items: &[&str]) -> Fighter {
    fighter(&Person { runes: vec![rune], ..person(champion, 11) }, items)
}

fn sets_off(fighter: &Fighter) -> (&combat::Ability, &[Condition]) {
    let found = fighter.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { does, when, .. } => Some((&**does, when.as_slice())),
        _ => None,
    });
    found.expect("the rune sets something off")
}

#[test]
fn electrocute_on_the_third_hit() {
    // 70 to 240 over 18 levels is 170 at 11, + 5% of the ability power, every 20 s, once three hits
    // land within 3 s.
    let lux = with("Lux", 8112, &["Lich Bane"]);
    let bolt = lux.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { on: Event::Nth { every: 3, within: 3.0, .. }, does, .. }
            if (does.cooldown - 20.0).abs() < 1e-9 =>
        {
            Some(&**does)
        }
        _ => None,
    });
    close(cast(&lux, bolt.expect("it strikes"))[1], 70.0 + 10.0 * 10.0 + 0.05 * 100.0);
}

#[test]
fn conqueror_at_twelve_stacks() {
    // 1.8 to 4 adaptive a stack over 18 levels: 3.09 at 11, 0.6 of which is attack damage; two
    // stacks an attack for a melee champion. At the top it heals 8% of the damage.
    let garen = with("Garen", 8010, &[]);
    let found = garen.effects.iter().find_map(|effect| match effect {
        Effect::Stacks(stacks) => Some(*stacks),
        _ => None,
    });
    let stacks = found.expect("it stacks");
    close(stacks.per_attack, 2.0);
    close(stacks.per_hit, 2.0);
    let adaptive = 1.8 + (4.0 - 1.8) * 10.0 / 17.0;
    close(stacks.max * stacks.each.attack_damage, 12.0 * adaptive * 0.6);
    // Nothing of the healing before that, and all of it is gone 5 s after the last hit.
    close(stacks.each.omnivamp, 0.0);
    close(stacks.at_max.omnivamp * 100.0, 8.0);
    close(stacks.seconds, 5.0);
}

#[test]
fn grasp_after_four_seconds_of_fighting() {
    // 3.5% of the maximum health to the target and 1.3% back, for a melee champion.
    let garen = with("Garen", 8437, &[]);
    let (grasp, when) = sets_off(&garen);
    let health = garen.stats.health;
    assert!(health >= 690.0 + 98.0 * TEN_LEVELS, "what it has piled up is on top");
    close(cast(&garen, grasp)[1], 0.035 * health);
    let heal = grasp.packets.iter().find(|packet| packet.effect == combat::PacketEffect::Heal);
    close(on(&garen, &heal.expect("it heals").amount), 0.013 * health);
    assert!(matches!(when, [Condition::AfterSeconds(_)]));
}

#[test]
fn press_the_attack_on_the_third_attack() {
    // 40 to 160 over 18 levels: 110.6 at 11; then 8% more of everything.
    let garen = with("Garen", 8005, &[]);
    let (burst, _) = sets_off(&garen);
    close(cast(&garen, burst)[0], 40.0 + 120.0 * 10.0 / 17.0);
    let third = |on: &Event| matches!(on, Event::Nth { counted: Counted::ATTACKS, every: 3, .. });
    let raises = |ability: &combat::Ability| {
        let more = PacketEffect::Boost { stat: BoostStat::Damage, seconds: 60.0 };
        ability.packets.iter().any(|packet| {
            packet.effect == more && packet.aim == Aim::Caster && (on(&garen, &packet.amount) - 0.08).abs() < 1e-9
        })
    };
    let mut goes_off = garen.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { on, does, .. } => Some((on, does)),
        _ => None,
    });
    assert!(goes_off.clone().all(|(on, _)| third(on)), "nothing of it before the third attack");
    assert!(goes_off.any(|(_, does)| raises(does)), "8% more damage once exposed");
}

#[test]
fn bone_plating_takes_off_three_hits_and_shields_nothing() {
    let garen = with("Garen", 8473, &[]);
    let (plating, _) = sets_off(&garen);
    // 30 to 60 over 18 levels, off each of the next three hits for 1.5 s.
    let packet = plating.packets.first().expect("it does something");
    assert_eq!(packet.effect, PacketEffect::Guard { hits: 3.0, seconds: 1.5 });
    close(on(&garen, &packet.amount), 30.0 + 30.0 * 10.0 / 17.0);
}

#[test]
fn a_comet_near_or_far_is_one_comet() {
    let lux = with("Lux", 8229, &[]);
    let waits = lux.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { does, .. } => Some(does.waits_with),
        _ => None,
    });
    let waits: Vec<_> = waits.collect();
    assert!(matches!(waits[..], [Some(a), Some(b)] if a == b), "{waits:?}");
}

#[test]
fn guardian_waits_for_the_damage_it_says() {
    let lux = with("Lux", 8465, &[]);
    let on = lux.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { on, .. } => Some(*on),
        _ => None,
    });
    // So much damage within 2.5 s, not the first blow.
    assert!(matches!(on, Some(Event::HurtBy { damage, within: 2.5 }) if damage > 50.0), "{on:?}");
}
