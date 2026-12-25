//! Real matches fought again, with made-up ones.

mod common;

use coach::facts::{compare, deadly, replays, sample, Played, Tier};
use combat::Tuning;
use common::matches::{drawn, drawn_among, ended, ready, THREADS};
use common::{world, Draw};
use gamedata::{Champion, DamageType};

#[test]
fn a_simulator_that_tells_the_truth_beats_every_guess() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(71);
    let played = drawn(world, &mut draw, 4);
    let real = ended(world, &played, &Tuning::default(), &mut draw);
    let found = compare(&ready(world, &real), &Tuning::default(), THREADS);
    assert_eq!(found.matches, 4);
    for row in &found.rows {
        assert!(row.simulator < 0.25 * row.even.min(row.lane), "{row:?}");
    }
    for lane in &found.lanes {
        assert_eq!(lane.players, 8);
        assert_eq!(lane.real[1].is_none(), lane.name == "JUNGLE");
    }
}

#[test]
fn what_cannot_be_a_match_of_two_teams_is_left_out() {
    let Some(world) = world() else { return };
    let played = drawn(world, &mut Draw::new(5), 1);
    let but = |change: &dyn Fn(&mut Played)| {
        let mut other = played.clone();
        change(&mut other[0]);
        replays(&world.sheets, &world.typical, &other, 1).1.len()
    };
    assert_eq!(but(&|_| ()), 0);
    assert_eq!(but(&|m| m.minutes = 4.0), 1);
    assert_eq!(but(&|m| m.minutes = f64::NAN), 1);
    assert_eq!(but(&|m| m.players.truncate(9)), 1);
    assert_eq!(but(&|m| m.players[1].spells = vec![4, 32]), 1);
    assert_eq!(but(&|m| m.players[3].champion = "Nobody".to_string()), 1);
}

#[test]
fn a_wrong_lane_is_put_right_by_what_the_player_brought() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(9);
    let told = drawn(world, &mut draw, 1);
    let mut wrong = told.clone();
    // Three junglers, one of them with Smite: the client does this.
    wrong[0].players[0].lane = "JUNGLE".to_string();
    wrong[0].players[4].lane = "JUNGLE".to_string();
    let figures = |played: &[Played]| {
        let found = compare(&ready(world, played), &Tuning::default(), 1);
        let jungle = found.lanes.into_iter().find(|lane| lane.name == "JUNGLE");
        jungle.expect("five lanes").simulated
    };
    assert_eq!(figures(&told), figures(&wrong));
}

#[test]
fn what_a_player_ended_with_is_what_they_fight_with() {
    let Some(world) = world() else { return };
    let rich = drawn(world, &mut Draw::new(12), 1);
    let mut poor = rich.clone();
    // The marksman of the first team: the fourth seat.
    let player = &mut poor[0].players[3];
    (player.items, player.gold, player.level) = (Vec::new(), 6000.0, 9);
    let dealt = |played: &[Played]| {
        let replay = ready(world, played).remove(0);
        let shares = replay.shares(&Tuning::default()).expect("a fight");
        shares[0][3].expect("a share")
    };
    assert!(dealt(&poor) < 0.7 * dealt(&rich));
}

#[test]
fn kinds_of_damage_are_compared_where_the_file_tells_them() {
    let Some(world) = world() else { return };
    let physical = |c: &Champion| c.damage_type == DamageType::Ad;
    let mut played = drawn_among(world, &mut Draw::new(33), 3, physical);
    let rows = |played: &[Played]| {
        let ready = ready(world, played);
        compare(&ready, &Tuning::default(), THREADS).rows
    };
    assert_eq!(rows(&played).len(), 3);
    for player in played.iter_mut().flat_map(|one| &mut one.players) {
        player.physical_to_champions = Some(18_000.0);
        player.magic_to_champions = Some(1_000.0);
        player.true_to_champions = Some(1_000.0);
    }
    let rows = rows(&played);
    let kinds = rows.last().expect("four rows");
    assert_eq!(rows.len(), 4);
    assert!(kinds.simulator < 0.5 * kinds.even, "{kinds:?}");
}

#[test]
fn a_sample_of_a_file_is_fair_and_always_the_same() {
    let path = std::env::temp_dir().join(format!("coach-sample-{}.json", std::process::id()));
    let one = |at: usize| format!(r#"{{"minutes": {at}, "tier": "GOLD", "players": []}}"#);
    let all: Vec<String> = (0..50).map(one).collect();
    std::fs::write(&path, format!("[{}]", all.join(","))).expect("a file");
    let taken = |count, seed| {
        let (some, there) = sample(&path, count, seed).expect("the file reads");
        assert_eq!(there, 50);
        some.iter()
            .map(|one| one.minutes as usize)
            .collect::<Vec<_>>()
    };
    assert_eq!(taken(None, 1), (0..50).collect::<Vec<_>>());
    assert_eq!(taken(Some(8), 1), taken(Some(8), 1));
    let mut seen = [0; 50];
    for seed in 0..500 {
        let some = taken(Some(10), seed);
        assert_eq!(some.len(), 10);
        assert!(
            some.windows(2).all(|two| two[0] < two[1]),
            "in the file's order: {some:?}"
        );
        some.iter().for_each(|&at| seen[at] += 1);
    }
    // A hundred times each, give or take: the first of the file no more often than the last.
    assert!(
        seen.iter().all(|count| (60..150).contains(count)),
        "{seen:?}"
    );
    std::fs::remove_file(&path).expect("the file was there");
}

#[test]
fn ranks_are_told_in_three_parts() {
    assert_eq!(Tier::of("SILVER"), Some(Tier::Low));
    assert_eq!(Tier::of("EMERALD"), Some(Tier::Middle));
    assert_eq!(Tier::of("CHALLENGER"), Some(Tier::High));
    assert_eq!(Tier::of(""), None);
}

#[test]
fn a_trade_in_a_lane_kills_less_often_than_the_other_fights() {
    let Some(world) = world() else { return };
    let found = deadly(&world.sheets, &world.typical, THREADS).expect("every lane has champions");
    assert!(
        found
            .iter()
            .flatten()
            .all(|chance| (0.01..0.9).contains(chance)),
        "{found:?}"
    );
    for ((lane, alone), team) in found[0].iter().zip(found[1]).zip(found[2]) {
        assert!(*lane < alone.min(team), "{found:?}");
    }
    assert_eq!(
        deadly(&world.sheets, &world.typical, 1),
        Some(found),
        "on any number of threads"
    );
}
