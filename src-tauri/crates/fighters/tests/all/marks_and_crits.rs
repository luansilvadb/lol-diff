//! What can be a critical strike and what counts twice or three times, as the words of the game put it.

use super::common::{at_11, close, fighter, on, triggered};
use combat::{
    simulate, Ability, Against, Aim, Condition, Counted, Effect, Event, Fighter, Packet, PacketEffect, Rule, Scene,
    Stats, Tag,
};

fn dealt(made: &Fighter, ability: &Ability, wanted: impl Fn(&Packet) -> bool) -> f64 {
    ability.packets.iter().filter(|packet| wanted(packet)).map(|packet| on(made, &packet.amount)).sum()
}

#[test]
fn only_the_attack_damage_of_the_e_of_vi_can_be_critical() {
    let made = fighter(&at_11("Vi"), &["Infinity Edge"]);
    let e = &made.abilities[1];
    // The attack makes its own critical strike: of attack damage the ability adds nothing to it, and
    // the rest it adds, at rank 3 60 + 10% of attack damage, is never critical.
    for target in [Aim::Enemy, Aim::Splash { targets: 1.0 }] {
        let plain = dealt(&made, e, |packet| packet.aim == target && !packet.crit);
        close(plain, 60.0 + 0.1 * (made.stats.base_attack_damage + made.stats.bonus_attack_damage));
    }
    close(dealt(&made, e, |packet| packet.aim == Aim::Enemy && packet.crit), 0.0);
}

#[test]
fn the_blast_of_the_e_of_kayle_can_be_critical() {
    let made = fighter(&at_11("Kayle"), &[]);
    let beside = |packet: &&Packet| matches!(packet.aim, Aim::Splash { .. });
    let blast: Vec<&Packet> = made.abilities[2].packets.iter().filter(beside).collect();
    assert!(!blast.is_empty() && blast.iter().all(|packet| packet.crit));
}

#[test]
fn the_charged_attack_of_kennen_leaves_a_mark_on_one_attack_in_five() {
    let made = fighter(&at_11("Kennen"), &[]);
    let share = made.effects.iter().find_map(|effect| match effect {
        Effect::Rule(Rule::AttacksCount { counted, share }) if counted.attacks => Some(*share),
        _ => None,
    });
    close(share.expect("a share of the attacks"), 0.2);
}

#[test]
fn the_evolved_w_of_kaisa_leaves_three_marks() {
    let most = |items: &[&str]| {
        let made = fighter(&at_11("Kaisa"), items);
        let marks = made.effects.iter().filter_map(|effect| match effect {
            Effect::Rule(Rule::HitsMore { abilities: 0b10, hits }) => Some(*hits),
            _ => None,
        });
        marks.fold(0.0, f64::max)
    };
    close(most(&[]), 2.0);
    close(most(&["Nashor's Tooth", "Rabadon's Deathcap"]), 3.0);
}

#[test]
fn what_comes_with_each_attack_of_corki_keeps_its_critical_strikes_apart() {
    let made = fighter(&at_11("Corki"), &["Infinity Edge"]);
    let carried = made.effects.iter().find_map(|effect| match effect {
        Effect::OnHit(hit) => Some(hit),
        _ => None,
    });
    let hit = carried.expect("magic with each attack");
    // A fifth of attack damage, which strikes as the attack does: the average is the simulator's to
    // work in, or a cut on critical strikes would find nothing to take.
    assert!(hit.crit && made.stats.crit_chance > 0.0);
    close(on(&made, &hit.damage), 0.2 * (made.stats.base_attack_damage + made.stats.bonus_attack_damage));
}

#[test]
fn the_critical_strikes_of_ashe_are_no_bigger_than_her_other_attacks() {
    let made = fighter(&at_11("Ashe"), &["Infinity Edge"]);
    let shot = Fighter { abilities: Vec::new(), ..made };
    let chance = shot.stats.crit_chance;
    assert!(chance > 0.0);
    let dealt = |effects: Vec<Effect>| {
        let stats = Stats { health: 1.0e6, attack_range: 5000.0, ..Stats::default() };
        let dummy = Fighter { stats, level: 11, effects, ..Fighter::default() };
        let mine = std::slice::from_ref(&shot);
        simulate(Scene::TeamFight, mine, &[dummy]).expect("both sides stand").mine[0].damage_dealt
    };
    // "Critical strikes deal no extra damage": what takes 30% off them takes it from as many
    // attacks as are critical, each the size of any other.
    let cut = Effect::Reduce { share: 0.3, against: Against::Criticals };
    close(dealt(vec![cut]) / dealt(Vec::new()), 1.0 - 0.3 * chance);
    // Nobody else is like it.
    assert!(!fighter(&at_11("Caitlyn"), &[]).stats.even_crits);
}

/// What sets off each heal the champion gives by itself, and what has to be so.
fn heals(champion: &str) -> Vec<(Event, Vec<Condition>)> {
    let made = fighter(&at_11(champion), &[]);
    let heals = |does: &Ability| does.packets.iter().any(|packet| packet.effect == PacketEffect::Heal);
    let healing = triggered(&made).filter(|(_, _, does)| heals(does));
    healing.map(|(on, when, _)| (*on, when.clone())).collect()
}

#[test]
fn the_w_of_volibear_only_heals_from_a_wound_it_already_made() {
    // The first W on an enemy only wounds: of every two on it, one finds a wound.
    let w = Counted::ability(1);
    let given = heals("Volibear");
    assert!(matches!(given[..], [(Event::Nth { counted, every: 2, .. }, _)] if counted == w), "{given:?}");
}

#[test]
fn what_viego_takes_from_a_mark_needs_the_mark_there() {
    let given = heals("Viego");
    let marked = |when: &[Condition]| matches!(when, [Condition::Tagged { tag: Tag::Mark(_) }]);
    let on_attacks = given.iter().filter(|(on, _)| *on == Event::Counted(Counted::ATTACKS));
    assert!(on_attacks.count() == 1 && given.iter().any(|(_, when)| marked(when)), "{given:?}");
}
