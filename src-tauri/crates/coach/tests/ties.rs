//! Builds worth as much as each other: each is bought as often as its share says.

use coach::{Build, Tied, Typical};

fn build() -> Build {
    let tied = |first: u32, share: f64| Tied {
        order: vec![first, 9],
        share,
    };
    Build {
        order: vec![1, 9],
        ties: vec![tied(2, 0.3), tied(3, 0.2)],
        ..Build::default()
    }
}

#[test]
fn every_order_comes_up_as_often_as_its_share() {
    let build = build();
    let mut seen = [0; 4];
    for at in 0..1000 {
        let part = (f64::from(at) + 0.5) / 1000.0;
        seen[build.order_at(part)[0] as usize] += 1;
    }
    assert_eq!(seen, [0, 500, 300, 200]);
}

#[test]
fn without_ties_there_is_one_order_for_all() {
    let alone = Build {
        ties: Vec::new(),
        ..build()
    };
    for part in [0.0, 0.5, 0.999] {
        assert_eq!(alone.order_at(part), [1, 9]);
    }
}

#[test]
fn a_table_made_before_ties_and_chances_is_still_read() {
    let old = r#"{"patch": "1", "cast": {}, "ranks": {}, "builds": {"Ann": {"TOP": {
        "start": [], "order": [1], "runes": [], "shards": [], "spells": []}}}}"#;
    let table: Typical = serde_json::from_str(old).expect("the old form reads");
    assert_eq!(table.deadly, None);
    assert!(table.builds["Ann"]["TOP"].ties.is_empty());
}
