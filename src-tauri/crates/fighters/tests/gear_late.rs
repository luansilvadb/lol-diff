//! What an item or a rune does a while after it is used: put on the ground it can be walked out of,
//! stuck to someone it cannot, and around its owner it finds whoever is near.

mod common;

use combat::{simulate_explained, Ability, Effect, Event, Fighter, PacketEffect, Scene, Shape, Source, Stats, Tuning};
use common::{fighter, person, triggered};
use fighters::{worth, Person};

fn in_team(champion: &str, items: &[&str], runes: &[u32]) -> Fighter {
    fighter(&Person { alone: false, runes: runes.to_vec(), ..person(champion, 11) }, items)
}

/// Someone with nothing but the button of the item, who hurts nobody otherwise.
fn presser(name: &str) -> Fighter {
    let made = in_team("Lulu", &[name], &[]);
    let button = made.abilities.last().expect("the button").clone();
    let stats = Stats { attack_speed: 0.0, health: 1.0e6, ..made.stats };
    Fighter { stats, level: 11, abilities: vec![button], current_health: Some(5.0e5), ..Fighter::default() }
}

fn walker(speed: f64) -> Fighter {
    let stats = Stats { health: 1.0e5, base_health: 1.0e5, move_speed: speed, ..Stats::default() };
    Fighter { stats, level: 11, ..Fighter::default() }
}

/// Damage and healing of the button in a fight of one against one.
fn pressed(by: &Fighter, on: &Fighter) -> [f64; 2] {
    let sides = (std::slice::from_ref(by), std::slice::from_ref(on));
    let (_, parts) = simulate_explained(Scene::TeamFight, sides.0, sides.1).expect("both sides stand");
    let own = parts.iter().filter(|part| part.mine && part.source == Source::Ability(0));
    own.fold([0.0; 2], |[damage, aid], part| [damage + part.damage, aid + part.aid])
}

#[test]
fn a_circle_that_takes_its_time_can_be_walked_out_of() {
    let redemption = presser("Redemption");
    let mut at_once = redemption.clone();
    at_once.abilities[0].lands_after = 0.0;
    let lands = |speed: f64| pressed(&redemption, &walker(speed))[0] / pressed(&at_once, &walker(speed))[0];
    // 2.5 s to get out of 550 around, and 65 of body. What the end of the fight takes off is the same.
    let by_hand = |speed: f64| 1.0 / (1.0 + (Tuning::default().dodging * speed * 2.5 / 615.0).powi(2));
    let (slow, fast) = (lands(200.0), lands(400.0));
    assert!(fast < slow - 0.1, "{fast:.2} of one who runs, {slow:.2} of one who walks");
    assert!((fast / slow - by_hand(400.0) / by_hand(200.0)).abs() < 0.03, "{fast:.3} and {slow:.3}");
}

#[test]
fn whoever_is_held_does_not_walk_out_of_the_circle() {
    let redemption = presser("Redemption");
    let mut jailer = redemption.clone();
    // Held from the start of the fight until long after.
    let root = combat::Control { kind: combat::ControlKind::Root, seconds: 60.0 };
    jailer.abilities.push(Ability { cooldown: 5.0, range: 3000.0, controls: vec![root], ..Ability::default() });
    let running = walker(400.0);
    let (free, held) = (pressed(&redemption, &running)[0], pressed(&jailer, &running)[0]);
    // All of it: the same circle on one who cannot take a step.
    let whole = pressed(&redemption, &walker(0.0))[0];
    assert!(free < 0.6 * whole, "{free:.0} of {whole:.0} on one who runs");
    // Only what goes out in the same instant as the hold itself is walked out of.
    assert!(held > 0.9 * whole, "{held:.0} of {whole:.0} on one who is held");
}

#[test]
fn enemies_who_walk_out_of_the_circle_take_no_healing_with_them() {
    let redemption = presser("Redemption");
    let healed = |speed: f64| pressed(&redemption, &walker(speed))[1];
    assert!(healed(200.0) > 100.0);
    assert!((healed(400.0) / healed(200.0) - 1.0).abs() < 0.02, "{} and {}", healed(400.0), healed(200.0));
}

fn late(made: &Fighter) -> &Ability {
    let mut all = triggered(made).map(|(_, _, does)| does).filter(|does| does.lands_after > 0.0);
    all.next().expect("something lands later")
}

#[test]
fn what_sticks_to_its_target_cannot_be_walked_out_of() {
    // Squall is applied to a champion, Scorch sets it on fire, and the explosion is on whom was hit.
    for made in [
        in_team("Lux", &["Stormsurge"], &[]),
        in_team("Lux", &[], &[8237]),
        in_team("Lux", &["Zaz'Zak's Realmspike"], &[]),
    ] {
        let late = late(&made);
        assert!(!late.aimed && late.shape == Shape::Single, "{late:?}");
    }
}

#[test]
fn what_opens_around_its_owner_holds_whoever_is_near() {
    // "When the effect ends, slow nearby enemies": within 500 of the owner, 2 s later.
    let owner = in_team("Lux", &["Celestial Opposition"], &[]);
    let wave = late(&owner);
    assert!(!wave.slows.is_empty());
    assert_eq!((wave.range, wave.width, wave.lands_after), (500.0, 500.0, 2.0));
}

#[test]
fn burning_ground_burns_whoever_is_on_it() {
    // 250 around whom the ultimate hit: at 340 a second they are out of it well before its 3 s.
    let lux = in_team("Lux", &["Malignance"], &[]);
    let burn = lux.effects.iter().find_map(|effect| match effect {
        Effect::Burn { seconds, .. } => Some(*seconds),
        _ => None,
    });
    let ultimate = lux.abilities.get(3).expect("Lux R");
    let hit = ultimate.packets.iter().find(|packet| {
        packet.aim == combat::Aim::Enemy && matches!(packet.effect, PacketEffect::Damage(_))
    }).expect("Lux R damages");
    let damage = worth(&hit.amount, &lux.stats, &common::target())
        * combat::mitigation::multiplier(common::target().magic_resist);
    let radius = 250.0 + 2.0_f64.powf(damage / 100.0);
    common::close(burn.expect("it burns") * 340.0, radius);
    let less = |packet: &&combat::Packet| matches!(packet.effect, PacketEffect::Strip { .. });
    let strip = triggered(&lux).flat_map(|(_, _, does)| &does.packets).find(less).expect("it cuts resistance");
    let PacketEffect::Strip { seconds, .. } = strip.effect else { panic!("{strip:?}") };
    common::close(seconds, radius / 340.0);
}

/// What the rune of someone about to die under fire gives in all, and each time it goes off.
fn guarded(change: impl Fn(&mut Ability)) -> [f64; 2] {
    let guards = |on: &Event| matches!(on, Event::HealthBelow(_) | Event::HurtBy { .. });
    let mut owner = in_team("Garen", &[], &[8465]);
    (owner.stats.health, owner.stats.base_health, owner.current_health) = (1.0e5, 1.0e5, Some(1.0e4));
    let mut each = 0.0;
    for effect in &mut owner.effects {
        if let Effect::Triggered { on, does, .. } = effect {
            if guards(on) {
                change(does);
                each = does.packets.iter().map(|packet| worth(&packet.amount, &owner.stats, &owner.stats)).sum();
            }
        }
    }
    let stats = Stats { base_attack_damage: 500.0, attack_speed: 0.8, ..walker(340.0).stats };
    let gun = Fighter { stats, level: 11, ..Fighter::default() };
    let team = [owner.clone(), in_team("Leona", &[], &[])];
    let (_, parts) = simulate_explained(Scene::TeamFight, &team, &[gun.clone(), gun]).expect("both sides stand");
    let of_rune = |source: Source| match source {
        Source::Effect(at) => matches!(&owner.effects[at], Effect::Triggered { on, .. } if guards(on)),
        _ => false,
    };
    let given = parts.iter().filter(|part| part.mine && part.fighter == 0 && of_rune(part.source));
    [given.map(|part| part.aid).sum(), each]
}

#[test]
fn guardian_shields_once_for_each_cooldown() {
    // A blow that would be the last and enough damage taken both happen here, all the time, and the
    // fight is over long before the rune is back.
    let [given, each] = guarded(|_| ());
    assert!(given > 0.4 * each && given < 1.1 * each, "{given:.0} of {each:.0} each time");
    // Each with a wait of its own would shield twice, and a short wait many times.
    let [apart, _] = guarded(|does| does.waits_with = None);
    let [often, _] = guarded(|does| does.cooldown = 1.0);
    assert!(apart > 1.5 * given && often > 2.0 * given, "{given:.0}, {apart:.0} apart, {often:.0} often");
}
