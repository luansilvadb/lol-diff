//! The table of strength kept with the code: small, whole, and true to what it says of itself.

mod common;

use std::path::Path;

use coach::draft::{Draft, Strength, KEPT};
use coach::Lane;
use common::strengths::damage;

const LANES: [Lane; 5] = [
    Lane::Top,
    Lane::Jungle,
    Lane::Middle,
    Lane::Bottom,
    Lane::Support,
];

fn kept() -> Strength {
    serde_json::from_str(KEPT).expect("the table reads")
}

#[test]
fn it_is_small_and_says_what_it_was_counted_from() {
    assert!(KEPT.len() < 150_000, "{} bytes", KEPT.len());
    let table = kept();
    assert_eq!(
        serde_json::to_string(&table).expect("a table is JSON"),
        KEPT.trim_end()
    );
    let matches: u32 = table.patches.iter().map(|(_, matches)| matches).sum();
    assert!(
        matches > 50_000 && table.half_life > 0.0,
        "{matches} matches"
    );
    for lane in &table.lanes {
        // Two picks a match, and only those of champions met too little are missing.
        let told: u32 = lane.champions.values().map(|own| own.matches).sum();
        assert!(
            told <= 2 * matches && told > 2 * matches * 9 / 10,
            "{told} of {matches}"
        );
        assert!(lane.champions.len() >= 40 && lane.lead.is_proven());
    }
}

#[test]
fn every_number_in_it_is_one_and_comes_with_its_margin() {
    let table = kept();
    let sound = |one: coach::draft::Measured| one.worth.is_finite() && one.margin > 0.0;
    for lane in &table.lanes {
        for (champion, own) in &lane.champions {
            assert!(sound(own.wins) && sound(own.gold), "{champion}: {own:?}");
            assert!(
                own.wins.worth.abs() < 15.0 && own.gold.worth.abs() < 1500.0,
                "{champion}"
            );
        }
        let pairs = lane.pairs.iter().flat_map(|pairs| &pairs.met);
        for (first, met) in pairs {
            for (second, pair) in met {
                assert!(
                    first < second && sound(pair.gold),
                    "{first} and {second}: {pair:?}"
                );
                let known = [first, second]
                    .iter()
                    .all(|id| lane.champions.contains_key(*id));
                assert!(
                    known,
                    "{first} and {second}: one of them is not in the table"
                );
            }
        }
    }
}

#[test]
fn the_notes_of_a_first_pick_go_from_good_to_bad_around_the_usual_one() {
    let table = kept();
    for lane in LANES {
        let draft = Draft {
            lane,
            ..Draft::default()
        };
        let notes = table.notes(&draft, &damage);
        let [best, .., worst] = &notes[..] else {
            panic!("{lane:?}: nobody to pick")
        };
        assert!(
            best.wins > 0.5 && worst.wins < -0.5,
            "{lane:?}: {best:?} and {worst:?}"
        );
        let most = notes.iter().filter(|note| note.wins.abs() < 3.0).count();
        assert!(
            10 * most > 8 * notes.len(),
            "{lane:?}: most champions are close to the usual"
        );
    }
}

/// Where the data folder is not there, there is nothing to compare with.
#[test]
fn whoever_is_in_it_is_a_champion_of_the_game() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = std::fs::read_to_string(root.join("../../../resources/data/champions.json"))
    else {
        return eprintln!("skipped: no resources/data");
    };
    let all: Vec<gamedata::Champion> = serde_json::from_str(&text).expect("the champions read");
    for champion in kept().lanes.iter().flat_map(|lane| lane.champions.keys()) {
        assert!(all.iter().any(|one| one.id == *champion), "{champion}");
    }
}
