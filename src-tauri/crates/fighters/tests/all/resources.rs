//! What mana and energy a champion pays as a key is used again or left on, and what gives them back.

use combat::{Aim, Delivery, Event, Fighter, PacketEffect};
use crate::common::{at_11, close, each, fighter, given_back, read_kits, triggered};
use fighters::Person;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

/// What each thing that gives mana back gives, and how long it takes.
fn given(made: &Fighter) -> Vec<(f64, Delivery, Aim)> {
    let packets = triggered(made).flat_map(|(_, _, does)| &does.packets);
    let mana = packets.filter(|packet| packet.effect == PacketEffect::Mana);
    mana.map(|packet| (fighters::worth(&packet.amount, &made.stats, &made.stats), packet.delivery, packet.aim))
        .collect()
}

fn gives(champion: &str) -> Vec<f64> {
    given(&fighter(&at_11(champion), &[])).into_iter().map(|(amount, ..)| amount).collect()
}

fn restore_events(made: &Fighter) -> Vec<Event> {
    triggered(made)
        .filter(|(_, _, does)| does.packets.iter().any(|packet| packet.effect == PacketEffect::Mana))
        .map(|(event, _, _)| *event)
        .collect()
}

#[test]
fn a_cost_grows_with_each_use_as_far_as_the_sheet_says() {
    let kassadin = fighter(&at_11("Kassadin"), &[]);
    let growth = kassadin.abilities[R].growth.expect("his ultimate");
    assert_eq!((growth.factor, growth.step, growth.most, growth.lasts), (2.0, 0.0, 4.0, 15.0));
    close(growth.ceiling, 0.2 * kassadin.stats.mana);
    // 40 more each time, up to 400.
    let kogmaw = fighter(&at_11("KogMaw"), &[]);
    let growth = kogmaw.abilities[R].growth.expect("his ultimate");
    assert_eq!((growth.factor, growth.step, growth.most, growth.lasts), (1.0, 40.0, 9.0, 8.0));
    assert_eq!(kogmaw.abilities[R].mana_cost, 40.0);
}

#[test]
fn what_is_left_on_is_paid_by_the_second() {
    // Anivia's storm, at rank 2: 45 a second for each two it is counted for, its first cost once.
    let anivia = fighter(&at_11("Anivia"), &[]);
    let storm = anivia.abilities.iter().find(|key| key.mana_first > 0.0).expect("her ultimate");
    assert_eq!((storm.mana_first, storm.mana_cost), (60.0, 90.0));
    // Singed leaves a trail that costs 13 a second and that haste does not make any faster.
    for items in [&[][..], &["Cosmic Drive"]] {
        let singed = fighter(&at_11("Singed"), items);
        let trail = &singed.abilities[Q];
        assert_eq!((trail.mana_cost, trail.mana_first), (26.0, 0.0));
        close(trail.cooldown / (1.0 + singed.stats.ability_haste / 100.0), 2.0);
    }
    let karthus = fighter(&at_11("Karthus"), &[]);
    assert_eq!(karthus.abilities[2].mana_cost, 2.0 * 54.0);
}

#[test]
fn what_is_said_to_last_is_paid_for_as_long() {
    // The breath at rank 5: 50 a second for its 3.25.
    let sol = fighter(&at_11("AurelionSol"), &[]);
    assert_eq!(sol.abilities[Q].mana_cost, 50.0 * 3.25);
    // 40, and 6% of the whole bar each second, for the half second it is held.
    let yi = fighter(&at_11("MasterYi"), &[]);
    close(yi.abilities[1].mana_cost, 40.0 + 0.06 * yi.stats.mana * 0.5);
}

#[test]
fn a_key_that_gives_back_gives_what_its_rank_and_the_level_say() {
    assert_eq!(gives("Akali"), [100.0]);
    // 55 from level 7, on three of each four casts.
    assert_eq!(gives("Ambessa"), [0.75 * 55.0]);
    assert_eq!(gives("Zed"), [30.0]);
    // A fifth of what is missing, half the bar.
    let kassadin = fighter(&at_11("Kassadin"), &[]);
    close(given(&kassadin)[0].0, 0.2 * 0.5 * kassadin.stats.mana);
    // Three quarters of the times: the mark's own 60 and the shot that set it off.
    let ezreal = fighter(&at_11("Ezreal"), &[]);
    close(given(&ezreal)[0].0, 0.75 * (60.0 + ezreal.abilities[Q].mana_cost));
    for champion in ["Garen", "Katarina"] {
        assert_eq!(gives(champion), [] as [f64; 0], "{champion}");
    }
}

#[test]
fn what_only_the_keys_own_kill_gives_back_comes_in_half_the_takedowns() {
    // Rend, Super Scorcher Breath and Plasma Fission give 20, 15 and 30 at these ranks.
    assert_eq!(gives("Kalista"), [10.0]);
    assert_eq!(gives("Smolder"), [7.5]);
    assert_eq!(gives("Velkoz"), [15.0]);
    for (champion, key) in [("Leblanc", Q), ("Annie", Q), ("Cassiopeia", E), ("Darius", W)] {
        let made = fighter(&at_11(champion), &[]);
        close(given(&made)[0].0, 0.5 * made.abilities[key].mana_cost);
    }
    // Any kill of his counts for Karthus, not only one by Defile.
    assert_eq!(gives("Karthus"), [30.0]);
}

#[test]
fn a_key_that_hits_gives_back_what_its_text_says() {
    let milio = fighter(&at_11("Milio"), &[]);
    close(given(&milio)[0].0, 0.5 * milio.abilities[Q].mana_cost);
    // The share climbs with the rank: 40% of 60 at the first, half of 120 at the fifth.
    assert_eq!(gives("TahmKench"), [0.4 * 60.0]);
    let maxed = fighter(&Person { ranks: Some([5, 5, 3, 2]), ..at_11("TahmKench") }, &[]);
    close(given(&maxed)[0].0, 0.5 * 120.0);
    // One card in three, of the 70 of the first rank.
    assert_eq!(gives("TwistedFate"), [0.33 * 70.0]);
    // No sooner than the mark that lets her claim a splinter comes back.
    let syndra = fighter(&at_11("Syndra"), &[]);
    let waits: Vec<f64> = triggered(&syndra)
        .filter(|(_, _, does)| does.packets.iter().any(|packet| packet.effect == PacketEffect::Mana))
        .map(|(_, _, does)| does.cooldown)
        .collect();
    assert_eq!(waits, [8.0]);
}

#[test]
fn what_the_words_give_back_reaches_the_fighter() {
    // Fizz's on a kill of its own, Evelynn's on the hit that spends her mark.
    assert_eq!((gives("Fizz").len(), gives("Evelynn").len()), (1, 1));
    // The same kill leaves 1 s of the 7 of the first rank, on the half of them his own blow makes.
    let fizz = fighter(&at_11("Fizz"), &[]);
    let sooner = given_back(&fizz, |on| matches!(on, Event::Takedown));
    assert_eq!(sooner, [(1 << 1, false, 0.5 * 6.0)]);
    // Syndra's mark takes two ability hits on the same enemy.
    let syndra = fighter(&at_11("Syndra"), &[]);
    assert!(matches!(restore_events(&syndra)[..], [Event::Nth { every: 2, .. }]));
}

#[test]
fn energy_from_a_shadow_takes_a_hit_that_lands() {
    let zed = fighter(&at_11("Zed"), &[]);
    let events = restore_events(&zed);
    assert!(matches!(events[..], [Event::Landed(counted)] if counted.abilities != 0), "{events:?}");
}

#[test]
fn what_takes_its_time_or_is_for_a_friend() {
    let singed = fighter(&at_11("Singed"), &[]);
    let (amount, delivery, _) = given(&singed)[0];
    // Rank 2 of the potion.
    assert_eq!((amount, delivery), (275.0, Delivery::OverTime { seconds: 25.0 }));
    // Alone, nobody is there to give it to.
    assert!(gives("Yuumi").is_empty());
    let yuumi = fighter(&Person { alone: false, ..at_11("Yuumi") }, &[]);
    assert!(matches!(given(&yuumi)[..], [(_, _, Aim::Ally(_))]));
}

#[test]
fn every_resource_champion_restores_on_its_reported_event() {
    let champions = [
        "Akali", "Ambessa", "Annie", "Brand", "Cassiopeia", "Chogath", "Darius", "Ezreal", "Hwei",
        "Jayce", "Kalista", "Karthus", "Kassadin", "Kennen", "Leblanc", "Leesin", "Malzahar", "Milio",
        "Pyke", "Shen", "Singed", "Smolder", "Syndra", "TahmKench", "TwistedFate", "Velkoz", "Xerath",
        "Yuumi", "Zed",
    ];
    for champion in champions {
        let mut person = at_11(champion);
        if champion == "Yuumi" {
            person.alone = false;
        }
        let events = restore_events(&fighter(&person, &[]));
        assert!(!events.is_empty(), "{champion} has no resource return");
        // Only Kennen is paid for each enemy: the rest once a use, however many it goes through.
        if champion == "Kennen" {
            assert!(events.iter().any(|event| matches!(event, Event::Counted(_))), "{champion}");
        } else {
            assert!(events.iter().all(|event| !matches!(event, Event::Counted(_))), "{champion}");
        }
    }
}

/// Essence Reaver gives mana back: to who has none, energy and other bars included, it is only its
/// stats and its blow, so it is worth no more to them for what it restores.
#[test]
fn mana_given_back_is_nothing_to_who_has_no_mana() {
    let restores = |champion: &str, items: &[&str]| {
        restore_events(&fighter(&at_11(champion), items)).len()
    };
    let reaver = ["Essence Reaver"];
    assert!(restores("Ezreal", &reaver) > restores("Ezreal", &[]));
    let (champions, _) = read_kits();
    let manaless: Vec<_> = champions.iter().filter(|one| one.resource != "MANA").collect();
    assert!(manaless.iter().any(|one| one.id == "Rengar"));
    each(&manaless, |one| {
        assert_eq!(restores(&one.id, &reaver), restores(&one.id, &[]), "{}", one.id);
        let bar = |items: &[&str]| fighter(&at_11(&one.id), items).stats.mana;
        assert_eq!(bar(&reaver), bar(&[]), "{}", one.id);
    });
}
