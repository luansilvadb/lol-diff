//! What items do in a team and not alone, by hand from the wiki's figures (patch 16.24).

mod common;

use combat::{simulate, Ability, Aim, Condition, Delivery, Effect, Event, Fighter, PacketEffect, Scene, Stat};
use common::{close, fighter, item, on, person, sheets};
use fighters::{prepare, LeftOut, Person, Why};

fn in_team(champion: &str) -> Person {
    Person { alone: false, ..person(champion, 11) }
}

fn set_off(fighter: &Fighter) -> impl Iterator<Item = (&Event, &Vec<Condition>, &Ability)> {
    fighter.effects.iter().filter_map(|effect| match effect {
        Effect::Triggered { on, when, does } => Some((on, when, &**does)),
        _ => None,
    })
}

fn notes(who: &Person, name: &str) -> Vec<LeftOut> {
    prepare(sheets(), who).expect("a sheet").item_left_out(item(name).0)
}

/// The rules on a second owner that a fighter with these items carries.
fn shared(champion: &str, items: &[&str]) -> Vec<combat::Shared> {
    let made = fighter(&in_team(champion), items);
    let pressed = made.abilities.iter().filter_map(|ability| ability.shared);
    pressed.chain(set_off(&made).filter_map(|(_, _, does)| does.shared)).collect()
}

#[test]
fn two_owners_of_one_item_share_a_group_and_other_items_do_not() {
    let (ornn, lulu) = (shared("Ornn", &["Locket of the Iron Solari"]), shared("Lulu", &["Locket of the Iron Solari"]));
    assert_eq!(ornn, lulu);
    assert_eq!((ornn.len(), ornn[0].seconds, ornn[0].share), (1, 20.0, 0.25));
    let redemption = shared("Lulu", &["Redemption"]);
    assert_eq!((redemption[0].seconds, redemption[0].share), (8.0, 0.5));
    assert_ne!(redemption[0].group, ornn[0].group);
}

/// What the heals and shields of an item that two of three hold add to a fight, when they come from
/// the first, from the second or from both.
fn worth_in_a_team(name: &str, keep_rule: bool) -> [f64; 3] {
    let make = |champion: &str, item: &str, goes_off: bool| {
        let mut made = fighter(&in_team(champion), &[item]);
        for ability in made.abilities.iter_mut().filter(|ability| ability.shared.is_some()) {
            // The rule has no word for damage, which adds up there: `item_left_out` tells it.
            ability.packets.retain(|packet| goes_off && !matches!(packet.effect, PacketEffect::Damage(_)));
            ability.shared = ability.shared.filter(|_| keep_rule);
        }
        made
    };
    let theirs = [
        make("Darius", "Stridebreaker", true),
        make("Vi", "Black Cleaver", true),
        make("Caitlyn", "Infinity Edge", true),
    ];
    let fight = |first: bool, second: bool| {
        let mine = [make("Ornn", name, first), make("Lulu", name, second), make("Jinx", "Infinity Edge", true)];
        simulate(Scene::TeamFight, &mine, &theirs).expect("a fight").margin
    };
    let none = fight(false, false);
    [fight(true, false) - none, fight(false, true) - none, fight(true, true) - none]
}

#[test]
fn two_of_them_are_worth_less_than_twice_one() {
    for name in ["Locket of the Iron Solari", "Redemption"] {
        let [first, second, both] = worth_in_a_team(name, true);
        // What a fight is worth does not add up exactly: this alone only says which way it goes.
        assert!(both < first + second, "{name}: {both} against {first} and {second}");
        // It is the rule that does it, not the fight running out of things to save.
        let [_, _, in_full] = worth_in_a_team(name, false);
        assert!(both < 0.8 * in_full, "{name}: {both} against {in_full}");
    }
}

#[test]
fn what_two_owners_put_on_enemies_does_not_add_up_either() {
    for name in ["Black Cleaver", "Bloodletter's Curse"] {
        let groups = |champion: &str| -> Vec<Option<u32>> {
            let effects = fighter(&in_team(champion), &[name]).effects;
            effects
                .iter()
                .filter_map(|e| if let Effect::Shred { group, .. } = e { Some(*group) } else { None })
                .collect()
        };
        assert!(!groups("Leona").is_empty() && groups("Leona").iter().all(Option::is_some), "{name}");
        assert_eq!(groups("Leona"), groups("Vi"), "{name}");
    }
    // Reduced damage taken for another has no such word, and says so.
    let told = |left: &LeftOut| left.why == Why::NoWord && left.what.contains("second owner") && left.size > 0.0;
    assert!(notes(&in_team("Leona"), "Knight's Vow").iter().any(told));
    assert!(!notes(&person("Leona", 11), "Knight's Vow").iter().any(told));
}

#[test]
fn bolts_and_chains_carry_the_on_hit_effects_to_others() {
    for name in ["Runaan's Hurricane", "Statikk Shiv"] {
        let carried = |who: &Person| {
            let made = fighter(who, &[name]);
            set_off(&made).fold(0.0, |most: f64, (_, _, does)| most.max(does.on_hit))
        };
        // One and a half others at a time is the rule of thumb for a splash.
        close(carried(&in_team("Kalista")), 1.5);
        close(carried(&person("Kalista", 11)), 0.0);
        let left = notes(&in_team("Kalista"), name);
        assert!(left.iter().any(|left| left.why == Why::NoWord && left.what.contains("marks") && left.size == 1.5));
    }
}

#[test]
fn the_burn_pays_for_each_champion_it_is_on() {
    let power = |who: &Person| {
        let made = fighter(who, &["Blackfire Torch"]);
        let packets = set_off(&made).flat_map(|(_, _, does)| &does.packets);
        let boosts = packets.filter(|packet| matches!(packet.effect, PacketEffect::Boost { .. }));
        boosts.map(|packet| on(&made, &packet.amount)).fold(0.0, f64::max)
    };
    let alone = power(&person("Ahri", 11));
    assert!(alone > 0.0);
    close(power(&in_team("Ahri")), 2.5 * alone);
}

#[test]
fn everlasting_is_bigger_with_several_champions_near() {
    let shield = |who: &Person| {
        let made = fighter(who, &["Fimbulwinter"]);
        let found = set_off(&made)
            .flat_map(|(_, _, does)| &does.packets)
            .find_map(|packet| matches!(packet.effect, PacketEffect::Shield { .. }).then(|| on(&made, &packet.amount)));
        (found.expect("a shield"), made.stats.mana)
    };
    let (alone, mana) = shield(&person("Leona", 11));
    close(alone, 100.0 + 0.045 * mana);
    let (crowded, mana) = shield(&in_team("Leona"));
    close(crowded, 180.0 + 0.081 * mana);
}

#[test]
fn damage_lent_to_an_ally_is_dealt() {
    // 20 magic damage a hit for 6 s, on an ally with one attack a second.
    let made = fighter(&in_team("Soraka"), &["Ardent Censer"]);
    let lent = set_off(&made).find_map(|(on, _, does)| {
        let packet = does.packets.iter().find(|packet| matches!(packet.delivery, Delivery::OverTime { .. }))?;
        (*on == Event::Support).then_some((does.cooldown, packet))
    });
    let (wait, packet) = lent.expect("an ally's attacks");
    close(on(&made, &packet.amount), 120.0);
    assert_eq!((wait, packet.aim), (6.0, Aim::Enemy));
}

/// Healing that reads life steal, or comes with attacks, when that item is held.
fn drained(items: &[&str]) -> f64 {
    let made = fighter(&person("Aatrox", 11), items);
    let heals =
        set_off(&made).flat_map(|(_, _, does)| &does.packets).filter(|packet| packet.effect == PacketEffect::Heal);
    let of_dealt = |packet: &combat::Packet| {
        let dealt = packet.amount.terms.iter().filter(|term| term.stat == Stat::DamageDealt);
        dealt.map(|term| term.coef * made.stats.life_steal).sum::<f64>() + packet.amount.flat
    };
    heals.map(of_dealt).sum()
}

#[test]
fn life_steal_where_the_item_applies_it() {
    // Cleave heals by the life steal of what it deals: 100% of it, at the item's own 12%.
    let steal = fighter(&person("Aatrox", 11), &["Ravenous Hydra"]).stats.life_steal;
    assert!(steal > 0.0);
    close(drained(&["Ravenous Hydra"]), 2.0 * steal);
    // Nothing to steal with, nothing healed; with something, a third of a blow at each attack.
    close(drained(&["Kraken Slayer"]), 0.0);
    assert!(drained(&["Kraken Slayer", "Bloodthirster"]) > 0.0);
}

#[test]
fn casting_harder_costs_mana() {
    let made = fighter(&in_team("Cassiopeia"), &["Actualizer"]);
    let paid = made.abilities.last().expect("the button").mana_cost;
    let told = notes(&in_team("Cassiopeia"), "Actualizer");
    assert!(paid > 0.0);
    assert!(told.iter().any(|left| left.why == Why::Guessed && (left.size - paid).abs() < 1e-6), "{told:?}");
}
