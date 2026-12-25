//! What a champion calls, keeps, gives back and strikes again with, as the simulator gets it.

mod common;

use combat::{Aim, Effect, Fighter, PacketEffect, Rule, Strike};
use common::{at_11, fighter, on, person};
use fighters::Person;

fn made(champion: &str) -> Fighter {
    fighter(&person(champion, 16), &[])
}

#[test]
fn what_is_called_strikes_at_its_own_pace() {
    for champion in ["Heimerdinger", "Ivern", "Malzahar"] {
        let called = made(champion);
        let pace = called.effects.iter().find_map(|effect| match effect {
            Effect::Proxy { interval, .. } => Some(*interval),
            _ => None,
        });
        assert!(pace.is_some_and(|pace| pace > 0.0 && pace < 3.0), "{champion}: {pace:?}");
    }
    // Azir's soldiers strike when he orders it: at the pace of his own attacks.
    let azir = made("Azir");
    assert!(azir.effects.iter().any(|effect| matches!(effect, Effect::Proxy { interval, .. } if *interval == 0.0)));
}

#[test]
fn mordekaiser_shields_himself_with_what_he_kept() {
    let morde = made("Mordekaiser");
    let w = &morde.abilities[1];
    let shield = w.packets.iter().find(|packet| matches!(packet.effect, PacketEffect::Shield { .. }));
    let shield = shield.expect("a shield");
    let health = morde.stats.health;
    // Never under 5% of his health nor over 30%.
    let (least, most) = (shield.amount.floor.expect("a floor"), shield.amount.ceiling.expect("a ceiling"));
    assert!((least / health - 0.05).abs() < 0.001 && (most / health - 0.3).abs() < 0.001, "{least} {most}");
    let heal = w.packets.iter().find(|packet| packet.effect == PacketEffect::Heal).expect("a heal");
    assert!(heal.aim == Aim::Caster && heal.amount.ceiling.expect("a ceiling") < most);
}

#[test]
fn rammus_hurts_whoever_attacks_him() {
    let rammus = made("Rammus");
    let back = rammus.effects.iter().find_map(|effect| match effect {
        Effect::Reflect { damage, .. } => Some(on(&rammus, damage)),
        _ => None,
    });
    assert!(back.expect("thorns") > 10.0);
}

#[test]
fn yone_s_split_attacks_still_deal_his_whole_attack_damage() {
    let yone = made("Yone");
    let strikes: &[Strike] = yone
        .effects
        .iter()
        .find_map(|effect| match effect {
            Effect::AttackIs { hits, .. } => Some(hits.as_slice()),
            _ => None,
        })
        .expect("his attacks are split");
    let whole: f64 = strikes.iter().map(|strike| on(&yone, &strike.damage)).sum();
    let attack = yone.stats.base_attack_damage + yone.stats.bonus_attack_damage;
    assert!((whole / attack - 1.0).abs() < 0.01, "{whole} of {attack}");
}

#[test]
fn a_second_blow_carries_what_attacks_carry() {
    for champion in ["Akshan", "Lucian", "MasterYi"] {
        let share = made(champion).effects.iter().find_map(|effect| match effect {
            Effect::Rule(Rule::OnHitAgain { share }) => Some(*share),
            _ => None,
        });
        assert!(share.is_some_and(|share| share > 0.0 && share <= 1.0), "{champion}: {share:?}");
    }
}

#[test]
fn zeri_turns_speed_past_her_limit_into_attack_damage() {
    let items = ["Phantom Dancer", "Nashor's Tooth", "Guinsoo's Rageblade", "Wit's End", "Kraken Slayer"];
    let (plain, quick) = (made("Zeri"), fighter(&person("Zeri", 16), &items));
    assert!(quick.stats.attack_speed <= 1.5 + 1e-9, "{}", quick.stats.attack_speed);
    let caitlyn = |items: &[&str]| fighter(&person("Caitlyn", 16), items).stats.bonus_attack_damage;
    // The same items give another champion less attack damage.
    let gained = quick.stats.bonus_attack_damage - plain.stats.bonus_attack_damage;
    assert!(gained > caitlyn(&items) - caitlyn(&[]) + 5.0, "{gained}");
}

#[test]
fn veigar_s_dark_matter_comes_sooner_as_the_match_goes() {
    // A tenth less for every fifty stacks of his passive, which only time brings.
    let cooldown = |minute| fighter(&Person { minute, ..person("Veigar", 16) }, &[]).abilities[1].cooldown;
    let (early, late) = (cooldown(5.0), cooldown(40.0));
    assert!(late < early * 0.9 + 1e-9, "{early} {late}");
}

#[test]
fn taric_s_charges_heal_once_each() {
    // Five charges at rank 5, each 25 and 1% of his health.
    let taric = fighter(&at_11("Taric"), &[]);
    let heal = taric.abilities[0].packets.iter().find(|packet| packet.effect == PacketEffect::Heal);
    let healed = on(&taric, &heal.expect("a heal").amount);
    assert!((healed - (125.0 + 0.05 * taric.stats.health)).abs() < 0.5, "{healed}");
}
