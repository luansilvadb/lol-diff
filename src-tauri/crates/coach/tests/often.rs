//! How often people fight, read from made-up matches.

mod common;

use coach::facts::often::{by_kill, totals, Told};
use coach::facts::{Kill, Near, Played};
use common::matches::drawn;
use common::{world, Draw, World};

/// By place: the five of one team in the order of the lanes, then the five of the other.
const TOP: usize = 0;
const JUNGLE: usize = 1;
const MIDDLE: usize = 2;
const BOTTOM: usize = 3;
const SUPPORT: usize = 4;
const OTHERS: usize = 5;

fn kill(minute: f64, killer: usize, victim: usize, assists: &[usize]) -> Kill {
    Kill {
        minute,
        killer: Some(killer),
        victim,
        assists: assists.to_vec(),
        ..Kill::default()
    }
}

fn told(world: &World, kills: Vec<Kill>) -> Vec<Told> {
    let mut played = drawn(world, &mut Draw::new(3), 1);
    played[0].kills = kills;
    by_kill(&world.sheets, &world.typical, &played)
}

/// Deaths of a lane over the first ten minutes, in lane, encounters and team fights.
fn deaths(all: &[Told], lane: &str) -> [f64; 3] {
    let rows = all.iter().filter(|row| row.lane == lane && row.from < 10.0);
    rows.fold([0.0; 3], |sum, row| {
        std::array::from_fn(|scene| sum[scene] + row.deaths[scene] * row.played)
    })
}

#[test]
fn kills_are_told_apart_by_who_was_there() {
    let Some(world) = world() else { return };
    let all = told(
        world,
        vec![
            // Two against two in the lane they share.
            kill(6.0, BOTTOM, OTHERS + BOTTOM, &[SUPPORT]),
            kill(6.1, BOTTOM, OTHERS + SUPPORT, &[SUPPORT]),
            // The jungler and the middle laner find somebody alone.
            kill(7.0, JUNGLE, OTHERS + MIDDLE, &[MIDDLE]),
            // One after the other, with people in common: one fight of three against three.
            kill(8.0, OTHERS + TOP, TOP, &[OTHERS + JUNGLE]),
            kill(
                8.2,
                OTHERS + JUNGLE,
                JUNGLE,
                &[OTHERS + TOP, OTHERS + MIDDLE],
            ),
            kill(8.4, MIDDLE, OTHERS + MIDDLE, &[]),
        ],
    );
    assert_eq!(deaths(&all, "BOTTOM").map(f64::round), [1.0, 0.0, 0.0]);
    assert_eq!(deaths(&all, "SUPPORT").map(f64::round), [1.0, 0.0, 0.0]);
    assert_eq!(deaths(&all, "MIDDLE").map(f64::round), [0.0, 1.0, 1.0]);
    assert_eq!(deaths(&all, "TOP").map(f64::round), [0.0, 0.0, 1.0]);
    let jungle = all
        .iter()
        .find(|row| row.lane == "JUNGLE" && row.from == 5.0);
    let jungle = jungle.expect("five lanes");
    assert_eq!(jungle.size, Some(3.0));
    assert_eq!(jungle.met, Some([0.0, 0.0, 1.0, 0.0]));
}

#[test]
fn whoever_stood_near_counts_even_without_a_part_in_the_kill() {
    let Some(world) = world() else { return };
    let mut one = kill(7.0, TOP, OTHERS + TOP, &[]);
    assert_eq!(
        deaths(&told(world, vec![one.clone()]), "TOP").map(f64::round),
        [1.0, 0.0, 0.0]
    );
    one.near_killer = Some(Near::Count(2));
    one.near_victim = Some(Near::Who(vec![OTHERS + JUNGLE, OTHERS + MIDDLE]));
    assert_eq!(
        deaths(&told(world, vec![one]), "TOP").map(f64::round),
        [0.0, 0.0, 1.0]
    );
}

#[test]
fn a_file_is_read_with_and_without_its_kills() {
    let Some(world) = world() else { return };
    let text = r#"[
        {"minute": 5.5, "killer": 0, "victim": 5, "assists": [1], "near_killer": 1, "near_victim": null},
        {"minute": 6.0, "killer": null, "victim": 2, "near_killer": [], "near_victim": [3]},
        {"minute": 7.0, "killer": 40, "victim": 99}
    ]"#;
    let kills: Vec<Kill> = serde_json::from_str(text).expect("the shape told");
    let all = told(world, kills);
    // A tower, and people who are not there, are part of no fight.
    let sum: f64 = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"]
        .iter()
        .flat_map(|lane| deaths(&all, lane))
        .sum();
    assert!((sum - 1.0).abs() < 1e-9);
    assert!(told(world, Vec::new()).is_empty());
}

#[test]
fn totals_say_how_often_and_in_what_company() {
    let Some(world) = world() else { return };
    let mut played = drawn(world, &mut Draw::new(4), 2);
    let end = |one: &mut Played, minutes: f64, helped: f64| {
        one.minutes = minutes;
        for player in &mut one.players {
            (player.k, player.d) = ((minutes - 2.0) / 4.0, (minutes - 2.0) / 4.0);
            player.a = player.k * helped;
        }
    };
    end(&mut played[0], 22.0, 1.0);
    end(&mut played[1], 42.0, 1.5);
    let found = totals(&world.sheets, &world.typical, &played).expect("two teams");
    assert_eq!(found.matches, 2);
    assert!((found.deaths - 0.25).abs() < 1e-9);
    assert!(found
        .lane_deaths
        .iter()
        .all(|deaths| (deaths - 0.25).abs() < 1e-9));
    assert!((found.steady - 1.0).abs() < 0.1, "{}", found.steady);
    // From the middle of one match, minute 12, to that of the other, minute 22.
    let [start, more] = found.company;
    assert!((start + 12.0 * more - 1.0).abs() < 1e-6);
    assert!((start + 22.0 * more - 1.5).abs() < 1e-6);
    played.iter_mut().for_each(|one| one.players.truncate(9));
    assert!(totals(&world.sheets, &world.typical, &played).is_none());
}
