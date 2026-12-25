//! The value of each legendary item on its own for one request.

use engine::old_items::score_items;
use engine::{BuildRequest, ItemStyle, Threats};

use crate::common::{calm, champ, db};

#[test]
fn every_legendary_item_is_scored_with_its_situational_value_kept_apart() {
    let db = db();
    let healers = Threats { healing: 0.6, ..calm() };
    let request = BuildRequest { champion_id: "Jinx".into(), ..BuildRequest::default() };
    let score = |t: &Threats| score_items(&db, champ(&db, "Jinx"), ItemStyle::Marksman, t, &request).unwrap();
    let scored = score(&healers);
    let legendary: Vec<u32> = db.items().iter().filter(|i| i.category == "legendary").map(|i| i.id).collect();
    assert_eq!(scored.iter().map(|s| s.item.id).collect::<Vec<_>>(), legendary);
    for s in &scored {
        assert_eq!(s.sit_score, s.sit.iter().fold(0.0, |sum, r| sum + r.v), "{}", s.item.name_en);
        assert!(s.learned.is_empty());
    }
    let bases = |list: &[engine::old_items::Scored]| list.iter().map(|s| s.base).collect::<Vec<_>>();
    assert_eq!(bases(&scored), bases(&score(&calm())));
    assert!(scored.iter().any(|s| s.sit.iter().any(|r| r.key == "build.grievous")));
}
