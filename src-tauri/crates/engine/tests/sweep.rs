//! Timing, run by hand in release: the counter lists of a database. ENGINE_SWEEP_CANDIDATE names its
//! folder.

use std::fs;
use std::hint::black_box;
use std::time::Instant;

use engine::screens::{draft_board, DraftRequest, DraftSeat};
use engine::Db;

const ENEMIES: [Option<&str>; 5] = [None, Some("Darius"), Some("Ahri"), Some("Jinx"), Some("Leona")];
const ROLES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

fn seat(id: &str, role: &str) -> DraftSeat {
    DraftSeat { champion_id: Some(id.into()), role: Some(role.into()), ..Default::default() }
}

fn average(label: &str, times: u32, mut answer: impl FnMut()) {
    let start = Instant::now();
    (0..times).for_each(|_| answer());
    println!("{label}: {:.1} µs", start.elapsed().as_secs_f64() * 1e6 / f64::from(times));
}

#[test]
#[ignore = "needs ENGINE_SWEEP_CANDIDATE"]
fn time_the_engine() {
    let dir = std::env::var("ENGINE_SWEEP_CANDIDATE").expect("ENGINE_SWEEP_CANDIDATE is not set");
    let db = Db::read(|file| fs::read_to_string(format!("{dir}/{file}")).ok());
    assert!(!db.champions().is_empty(), "{dir} holds no database");
    assert!(db.strength().is_some(), "the candidate does not say how strong anybody is");

    let known = |enemy: &Option<&str>| enemy.is_none_or(|id| db.champion(id).is_some());
    for role in ROLES {
        for enemy in ENEMIES.into_iter().filter(known) {
            let enemies = enemy.map(|id| seat(id, role)).into_iter().collect();
            let request = DraftRequest { enemies, my_role: role.into(), ..Default::default() };
            let picks = draft_board(&db, &request, &[]).map_or(0, |board| board.all.len());
            assert!(picks > 0, "nobody to pick for {role} against {enemy:?}");
        }
    }

    let draft = DraftRequest {
        enemies: vec![seat("Zed", "MIDDLE"), seat("Jinx", "BOTTOM"), seat("Darius", "TOP")],
        allies: vec![seat("Malphite", "TOP"), seat("Vi", "JUNGLE")],
        my_role: "MIDDLE".into(),
        ..Default::default()
    };
    average("draftBoard", 200, || drop(black_box(draft_board(&db, black_box(&draft), &[]))));
}
