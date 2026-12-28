//! Stacks that come of troops killed with a key follow how soon it is back.

mod common;

use combat::Fighter;
use common::{cast, close, fighter, item, person, sheets};
use fighters::{prepare, Person};

/// Level, haste and stacks.
type Moment = (u8, f64, f64);

/// Whom the texts of the game give stacks for what a key kills, with the level and the haste an
/// ordinary one has at 15 and at 30 minutes, and the stacks they have always been given.
const ORDINARY: [(&str, [Moment; 2]); 4] = [
    ("Nasus", [(11, 39.0, 202.0), (17, 59.0, 427.0)]),
    ("Veigar", [(11, 25.0, 130.0), (16, 25.0, 280.0)]),
    ("Smolder", [(9, 24.0, 116.0), (15, 37.0, 240.0)]),
    ("AurelionSol", [(10, 12.0, 96.0), (16, 16.0, 216.0)]),
];

/// Points of haste of a component that gives nothing else.
const MOTE: &str = "Glowing Mote";
const OF_A_MOTE: f64 = 5.0;

fn stacks_of(champion: &str) -> &'static str {
    match champion {
        "Nasus" => "SiphoningStrikeStacks",
        "Veigar" => "PhenomenalEvil",
        "Smolder" => "DragonPractice",
        _ => "Stardust",
    }
}

fn at(champion: &str, level: u8, minute: f64) -> Person {
    Person { ranks: Some([5, 1, 3, 2]), minute, ..person(champion, level) }
}

/// Someone with this much haste, to the nearest component.
fn hasty(who: &Person, haste: f64) -> Fighter {
    let motes = vec![item(MOTE); (haste / OF_A_MOTE).round() as usize];
    let made = prepare(sheets(), who).expect("a sheet").with(&motes);
    close(made.stats.ability_haste, OF_A_MOTE * motes.len() as f64);
    made
}

/// What tells how many stacks someone has: the stat they give, or what the keys deal with them.
fn power(champion: &str, made: &Fighter) -> f64 {
    match champion {
        "Veigar" => made.stats.ability_power,
        _ => made.abilities.iter().flat_map(|key| cast(made, key)).sum(),
    }
}

/// The stacks someone has, by how much the same person shows with none and with a hundred.
fn stacks(champion: &str, who: &Person, haste: f64) -> f64 {
    let known = |count: f64| {
        let counters = vec![(stacks_of(champion).to_string(), count)];
        power(champion, &hasty(&Person { counters, ..who.clone() }, haste))
    };
    let (none, hundred) = (known(0.0), known(100.0));
    100.0 * (power(champion, &hasty(who, haste)) - none) / (hundred - none)
}

/// The two whose stacks are read straight off one figure.
const READ: [&str; 2] = ["Nasus", "Veigar"];

fn read() -> impl Iterator<Item = (&'static str, [Moment; 2])> {
    ORDINARY.into_iter().filter(|(champion, _)| READ.contains(champion))
}

#[test]
fn an_ordinary_player_has_as_many_as_ever() {
    for (champion, times) in read() {
        for ((level, haste, wanted), minute) in times.into_iter().zip([15.0, 30.0]) {
            let found = stacks(champion, &at(champion, level, minute), haste);
            // The level and the haste are whole ones and come to a stack or two.
            assert!((found - wanted).abs() <= 0.01 * wanted + 1.0, "{champion} at {minute}: {found} and not {wanted}");
        }
    }
}

#[test]
fn more_haste_is_more_stacks_and_less_is_fewer() {
    for (champion, times) in ORDINARY {
        for ((level, ..), minute) in times.into_iter().zip([15.0, 30.0]) {
            let who = at(champion, level, minute);
            let shown = [0.0, 20.0, 40.0, 80.0].map(|haste| power(champion, &hasty(&who, haste)));
            assert!(shown.is_sorted(), "{champion} at {minute}: {shown:?}");
            assert!(shown[3] > shown[0], "{champion} at {minute}: {shown:?}");
        }
    }
}

#[test]
fn no_haste_kills_more_troops_than_there_are() {
    // Seven and a half a minute for whoever is there from the first one: each is worth 4.5 to Nasus,
    // 1.17 to Veigar, and five and a quarter a minute more come to him from champions.
    for (champion, most) in [("Nasus", 7.5 * 4.5 * 28.5), ("Veigar", (7.5 * 1.17 + 5.25) * 28.0)] {
        let who = at(champion, 17, 30.0);
        let (much, all) = (stacks(champion, &who, 200.0), stacks(champion, &who, 500.0));
        assert!(much <= all && all <= most, "{champion}: {much}, {all} of {most:.0}");
        // It is come close to and not reached: early on there is little haste, whatever there is now.
        assert!(all > 0.75 * most, "{champion}: {all} of {most:.0}");
    }
}

#[test]
fn each_point_of_haste_brings_less_than_the_one_before() {
    for (champion, _) in read() {
        let who = at(champion, 17, 30.0);
        let [none, some, more] = [0.0, 50.0, 100.0].map(|haste| stacks(champion, &who, haste));
        assert!(more - some < some - none, "{champion}: {none}, {some}, {more}");
    }
}

#[test]
fn a_key_left_for_last_farms_less_and_one_not_learned_nothing() {
    let nasus = |ranks| stacks("Nasus", &Person { ranks: Some(ranks), ..at("Nasus", 11, 15.0) }, 40.0);
    let (first, last) = (nasus([5, 1, 3, 2]), nasus([1, 3, 5, 2]));
    assert!(last < 0.8 * first, "{last} and {first}");
    // 5.25 of Veigar's ten a minute come from champions hit and taken down, whatever he does with
    // his Q.
    let veigar = Person { ranks: Some([0, 5, 4, 2]), ..at("Veigar", 11, 15.0) };
    let found = stacks("Veigar", &veigar, 25.0);
    assert!((found - 68.0).abs() <= 1.0, "{found}");
}

#[test]
fn someone_ahead_in_levels_has_farmed_more() {
    let of = |level| stacks("Nasus", &Person { ranks: None, ..at("Nasus", level, 12.0) }, 30.0);
    let (behind, ahead) = (of(6), of(11));
    assert!(ahead > behind, "{behind} and {ahead}");
}

#[test]
fn stacks_that_no_key_farms_do_not_follow_haste() {
    let health = |champion: &str, haste| hasty(&at(champion, 11, 15.0), haste).stats.health;
    for champion in ["Sion", "Chogath", "Swain"] {
        assert_eq!(health(champion, 0.0), health(champion, 80.0), "{champion}");
    }
    let souls = |haste| hasty(&at("Thresh", 11, 15.0), haste).stats.armor;
    assert_eq!(souls(0.0), souls(80.0));
}

#[test]
fn what_the_caller_saw_wins_over_the_haste() {
    let counters = vec![("SiphoningStrikeStacks".to_string(), 300.0)];
    let seen = Person { counters, ..at("Nasus", 11, 15.0) };
    assert_eq!(power("Nasus", &hasty(&seen, 0.0)), power("Nasus", &hasty(&seen, 80.0)));
}

#[test]
fn haste_of_basic_abilities_alone_counts_too() {
    // Legend: Haste.
    let with = |runes| fighter(&Person { runes, ..at("Nasus", 11, 15.0) }, &[]);
    let (none, legend) = (with(Vec::new()), with(vec![9105]));
    assert!(power("Nasus", &legend) > power("Nasus", &none));
}
