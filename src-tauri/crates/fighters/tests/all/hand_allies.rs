//! What a champion does for its team beside healing and shielding it, and what it loses alone.

use combat::{Ability, Aim, AllyPick, BoostStat, Delivery, Effect, Fighter, Packet, PacketEffect};
use fighters::{prepare, Person};

use super::common::{self, fighter, person};

fn who(champion: &str, alone: bool) -> Person {
    Person { alone, ..person(champion, 16) }
}

/// The ability on a key, when it is one the champion presses.
fn on_key(champion: &str, alone: bool, key: &str) -> Option<Ability> {
    let (made, origins) = prepare(common::sheets(), &who(champion, alone)).expect("a sheet").explained(&[]);
    let place = origins.abilities.iter().position(|from| from == key)?;
    made.abilities.get(place).cloned()
}

fn team_key(champion: &str, key: &str) -> Ability {
    on_key(champion, false, key).unwrap_or_else(|| panic!("{champion} {key}"))
}

fn made(champion: &str, alone: bool) -> Fighter {
    fighter(&who(champion, alone), &[])
}

fn damage(packet: &&Packet) -> bool {
    matches!(packet.effect, PacketEffect::Damage(_)) && packet.aim == Aim::Enemy
}

fn on_attacks(packet: &&Packet) -> bool {
    matches!(packet.delivery, Delivery::NextAttacks { .. } | Delivery::OnAttacks { .. })
}

fn over_time(packet: &&Packet) -> bool {
    matches!(packet.delivery, Delivery::OverTime { .. })
}

fn screened(packet: &&Packet) -> bool {
    matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::DamageReduction, .. })
        && packet.aim == Aim::Ally(AllyPick::Others)
}

#[test]
fn an_empowered_attack_given_to_an_ally_leaves_the_champions_own() {
    // Nami's three blows go to the ally; alone she keeps them.
    let ally = team_key("Nami", "E");
    assert!(ally.packets.iter().filter(damage).all(|packet| over_time(&packet)), "{:?}", ally.packets);
    let own = on_key("Nami", true, "E").expect("cast on herself");
    assert!(own.packets.iter().filter(damage).all(|packet| on_attacks(&packet)), "{:?}", own.packets);
    // Sona's aura gives hers to an ally as well.
    let both = team_key("Sona", "Q");
    assert!(both.packets.iter().filter(damage).any(|packet| on_attacks(&packet)));
    assert!(both.packets.iter().filter(damage).any(|packet| over_time(&packet)));
}

#[test]
fn the_best_friend_of_yuumi_hits_harder_and_she_alone_does_not() {
    let added = |alone: bool| {
        let q = on_key("Yuumi", alone, "Q").expect("Q");
        q.packets.iter().filter(damage).filter(over_time).count()
    };
    assert_eq!((added(true), added(false)), (0, 1));
    // The bonus is the ally's: her own attacks get nothing.
    let q = team_key("Yuumi", "Q");
    assert!(!q.packets.iter().filter(damage).any(|packet| on_attacks(&packet)), "{:?}", q.packets);
}

#[test]
fn each_ally_milio_touches_carries_the_blow_of_his_passive() {
    let blow = |alone: bool| {
        let effects = made("Milio", alone).effects;
        let found = effects.iter().find_map(|effect| match effect {
            Effect::EveryNth { hits, .. } => hits.first().map(|strike| strike.damage.clone()),
            _ => None,
        });
        format!("{:?}", found.expect("the blow of each cast"))
    };
    assert_ne!(blow(false), blow(true));
}

#[test]
fn a_cleanse_the_text_gives_the_allies_reaches_them() {
    let lifts = |champion: &str, alone: bool| {
        let r = on_key(champion, alone, "R").expect("R");
        let cleanse = r.packets.iter().find(|p| matches!(p.effect, PacketEffect::Cleanse { .. }));
        cleanse.map(|packet| packet.aim)
    };
    assert_eq!(lifts("Milio", false), Some(Aim::Ally(AllyPick::All)));
    assert_eq!(lifts("Milio", true), Some(Aim::Caster));
    // Olaf's frees only himself.
    assert_eq!(lifts("Olaf", false), Some(Aim::Caster));
}

#[test]
fn a_wall_against_projectiles_protects_those_behind_it() {
    for (champion, key) in [("Braum", "E"), ("Yasuo", "W")] {
        assert!(team_key(champion, key).packets.iter().any(|packet| screened(&packet)), "{champion}");
        let alone = on_key(champion, true, key).expect("cast alone");
        assert!(!alone.packets.iter().any(|packet| screened(&packet)), "{champion}");
    }
}

#[test]
fn a_blink_to_a_friend_is_a_way_into_the_fight_and_never_out_of_it() {
    let r = team_key("Galio", "R");
    assert!(r.dash > 0.0, "{r:?}");
    let shields = |packet: &&Packet| matches!(packet.effect, PacketEffect::Shield { .. });
    assert!(
        r.packets.iter().filter(shields).any(|packet| packet.aim == Aim::Ally(AllyPick::Others)),
        "{:?}",
        r.packets
    );
    let shen = team_key("Shen", "R");
    let retreats = |packet: &Packet| packet.effect == PacketEffect::Retreat;
    assert!(shen.dash == 0.0 && !shen.packets.iter().any(retreats), "{shen:?}");
}

#[test]
fn soraka_passes_her_regeneration_on_to_who_she_heals() {
    let w = team_key("Soraka", "W");
    let heals: Vec<&Packet> = w.packets.iter().filter(|p| p.effect == PacketEffect::Heal).collect();
    assert_eq!(heals.len(), 2, "{heals:?}");
    assert!(heals.iter().any(over_time));
    assert!(heals.iter().all(|packet| packet.aim == Aim::Ally(AllyPick::Neediest)), "{heals:?}");
}

#[test]
fn a_key_that_helps_or_hurts_does_each_in_its_share() {
    let held = |alone: bool| on_key("Lulu", alone, "W").expect("W").controls[0].seconds;
    assert!(held(false) > 0.0 && held(false) < 0.75 * held(true), "{} {}", held(false), held(true));
    let speeds = |packet: &&Packet| {
        matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::AttackSpeed, .. }) && packet.aim != Aim::Caster
    };
    assert!(team_key("Lulu", "W").packets.iter().any(|packet| speeds(&packet)));
    assert!(!on_key("Lulu", true, "W").expect("W").packets.iter().any(|packet| speeds(&packet)));
}

#[test]
fn a_second_life_for_an_ally_is_health_held_for_who_is_in_danger() {
    let r = team_key("Zilean", "R");
    let held = r.packets.iter().find(|p| matches!(p.effect, PacketEffect::Shield { .. })).expect("a shield");
    assert_eq!(held.aim, Aim::Ally(AllyPick::StrongestInDangerOrCaster));
    assert!(on_key("Zilean", true, "R").is_none(), "alone it is only his own second life");
    let back = |alone: bool| {
        let effects = made("Zilean", alone).effects;
        let found = effects.iter().find_map(|effect| match effect {
            Effect::Revive { cooldown, .. } => Some(*cooldown),
            _ => None,
        });
        found.expect("a second life")
    };
    // Half of the uses go to an ally: his own comes half as often.
    assert!((back(false) / back(true) - 2.0).abs() < 1.0e-6);
}

#[test]
fn a_repeated_ability_repeats_its_hold_and_its_heals() {
    let effects = made("Seraphine", false).effects;
    let held = |effect: &Effect| match effect {
        Effect::EveryNth { crowd, .. } => !crowd.controls.is_empty(),
        _ => false,
    };
    assert!(effects.iter().any(held), "{effects:?}");
    let heals = |effect: &Effect| match effect {
        Effect::Triggered { does, .. } => does.packets.iter().any(|p| p.effect == PacketEffect::Heal),
        _ => false,
    };
    assert!(effects.iter().any(heals), "{effects:?}");
}
