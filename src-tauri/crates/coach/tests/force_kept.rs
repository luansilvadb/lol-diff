//! The list of the engine kept with the code: small, whole, and as it was written.

use std::path::Path;

use coach::force::{Force, KEPT, MINUTES};

fn kept() -> Force {
    serde_json::from_str(KEPT).expect("the list reads")
}

#[test]
fn it_is_small_and_whole() {
    assert!(KEPT.len() < 60_000, "{} bytes", KEPT.len());
    let force = kept();
    let again = serde_json::to_string(&force).expect("a list is JSON");
    assert_eq!(again, KEPT.trim_end());
    assert_eq!(force.minutes, MINUTES.map(|minute| minute as u32));
    let lanes: Vec<&str> = force.lanes.keys().map(String::as_str).collect();
    assert_eq!(lanes, ["bottom", "jungle", "middle", "support", "top"]);
    let own = force.lanes.values().flat_map(|of| of.champions.values());
    let fights: u64 = own.map(|own| u64::from(own.fights)).sum();
    assert!(
        force.fights == fights && fights > 1_000_000,
        "{fights} fights"
    );
}

#[test]
fn every_number_of_it_is_over_the_usual_pick_and_comes_with_its_margin() {
    for (lane, of) in &kept().lanes {
        assert!(of.champions.len() >= 20, "{lane}");
        let all = of.champions.iter();
        let mean = all.clone().map(|(_, own)| own.mean).sum::<f64>() / all.len() as f64;
        assert!(mean.abs() < 0.05, "{lane}: {mean}");
        for (id, own) in all {
            assert!(own.mean.abs() < 100.0 && own.margin > 0.0, "{id}: {own:?}");
            assert_eq!(own.moments.len(), MINUTES.len(), "{id}");
            // Everyone else of the lane was met.
            assert_eq!(own.faced as usize, of.champions.len() - 1, "{id}");
            assert!(own.beats <= own.faced, "{id}");
        }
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
    for champion in kept().lanes.values().flat_map(|of| of.champions.keys()) {
        assert!(all.iter().any(|one| one.id == *champion), "{champion}");
    }
}
