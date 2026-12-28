//! The kind of damage `coach facts` tells each part of a fight to be, read off what was thrown.

use coach::facts::damage_kinds;
use combat::{Ability, Aim, DamageType, Delivery, Effect, Fighter, Formula, Packet, PacketEffect, Rule, Scene};
use combat::{Stats, Strike, Theft};

fn fighter(health: f64, abilities: Vec<Ability>, effects: Vec<Effect>) -> Fighter {
    let stats = Stats {
        health,
        base_health: health,
        move_speed: 340.0,
        attack_range: 600.0,
        crit_damage: 2.0,
        ..Stats::default()
    };
    Fighter { stats, level: 11, current_health: None, current_mana: None, abilities, effects }
}

fn bolt(kind: DamageType, damage: f64, theft: Theft) -> Ability {
    let effect = PacketEffect::Damage(kind);
    let amount = Formula::flat(damage);
    let packet = Packet { effect, amount, delivery: Delivery::Instant, aim: Aim::Enemy, crit: false };
    Ability { cooldown: 2.0, range: 900.0, packets: vec![packet], theft, ..Ability::default() }
}

/// What the first of `mine` dealt: physical, magic and true.
fn dealt(mine: Fighter, theirs: Fighter) -> [f64; 3] {
    let fought = damage_kinds(Scene::Encounter, &[mine], &[theirs]).expect("a fight");
    fought[0][0]
}

#[test]
fn a_burst_past_death_is_of_the_kind_it_strikes_with() {
    let hits = vec![Strike::new(DamageType::True, Formula::flat(700.0))];
    let past = Rule::PastDeath { seconds: 4.0, casts: false, attacks: false, hits, attack_speed: None };
    let dying = fighter(400.0, Vec::new(), vec![Effect::Rule(past)]);
    let killer = fighter(20_000.0, vec![bolt(DamageType::Magic, 600.0, Theft::None)], Vec::new());
    let [physical, magic, true_damage] = dealt(dying, killer);
    assert!(true_damage > 100.0 && physical + magic < 1.0e-9, "{physical} {magic} {true_damage}");
}

#[test]
fn a_stolen_ultimate_is_of_the_kind_its_owner_throws() {
    let hijack = Theft::Hijack { per_attack_damage: 0.0, per_bonus_attack_damage: 0.0 };
    let key = Ability { cooldown: 2.0, range: 900.0, theft: hijack, ..Ability::default() };
    let thief = fighter(3000.0, vec![key], Vec::new());
    let owner = fighter(3000.0, vec![bolt(DamageType::Magic, 100.0, Theft::Takeable)], Vec::new());
    let [physical, magic, true_damage] = dealt(thief, owner);
    assert!(magic > 100.0 && physical + true_damage < 1.0e-9, "{physical} {magic} {true_damage}");
}
