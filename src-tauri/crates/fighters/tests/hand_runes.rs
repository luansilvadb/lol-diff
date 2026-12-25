//! Keystones, worked out by hand from the wiki's figures (patch 16.24).

mod common;

use combat::{Condition, Effect, Fighter};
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
    // 70 to 240 over 18 levels is 170 at 11, + 5% of the ability power, every 20 s.
    let lux = with("Lux", 8112, &["Lich Bane"]);
    let bolt = lux.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { does, .. } if (does.cooldown - 20.0).abs() < 1e-9 => Some(&**does),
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
        Effect::Stacking { per_attack, max, each, .. } => Some((*per_attack, *max, *each)),
        _ => None,
    });
    let (per_attack, max, each) = found.expect("it stacks");
    close(per_attack, 2.0);
    let adaptive = 1.8 + (4.0 - 1.8) * 10.0 / 17.0;
    close(max * each.attack_damage, 12.0 * adaptive * 0.6);
    close(max * each.omnivamp * 100.0, 8.0);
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
    let (burst, when) = sets_off(&garen);
    close(cast(&garen, burst)[0], 40.0 + 120.0 * 10.0 / 17.0);
    // The third attack is two waits after the first.
    let wait = 2.0 / garen.stats.attack_speed;
    assert!(matches!(when, [Condition::AfterSeconds(s)] if (s - wait).abs() < 1e-6), "{when:?} for {wait}");
    let raised =
        garen.effects.iter().any(|e| matches!(e, Effect::Amplify { share, .. } if (share - 0.08).abs() < 1e-9));
    assert!(raised, "8% more damage once exposed");
}
