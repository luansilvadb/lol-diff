//! The usual builds the app comes with keep to what goes together.

mod common;

use coach::tested::Tested;
use coach::Typical;
use common::mixes::refused;

/// The usual builds the app ships with, and those that are as good as each.
#[test]
fn no_usual_build_has_a_refused_pair() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let table: Typical = serde_json::from_str(&text).expect("the table reads");
    let tested: &Tested = table.tested.as_ref().expect("it goes along");
    assert_ne!(tested.choices.len(), 0);
    let lanes = |name: &str| common::LANES.iter().find(|(_, known)| *known == name);
    let mut seen = 0;
    for (who, builds) in &table.builds {
        for (name, build) in builds {
            let (lane, _) = *lanes(name).expect("a lane");
            let ties = build.ties.iter().map(|tied| &tied.order);
            for order in ties.chain([&build.order]) {
                let odd = refused(tested, (who, lane), order, &build.runes, &build.skills);
                assert_eq!(odd, [], "{who} {name}: {order:?}");
                seen += 1;
            }
        }
    }
    assert!(seen > 150, "{seen} builds");
}
