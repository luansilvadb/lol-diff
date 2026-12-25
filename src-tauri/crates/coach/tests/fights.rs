//! Who the fights of an answer are between, and what each stat is worth in them.

mod common;

use coach::{explain_match, worth, Seat};
use common::{effort, midgame, team, world, Draw, LANES};

#[test]
fn fights_are_as_small_as_real_ones_and_everyone_takes_part() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(14);
    let mut mine = team(world, &mut draw, |_| true);
    let me = mine.swap_remove(2);
    let known = midgame(me, mine, team(world, &mut draw, |_| true));
    let (_, why) =
        explain_match(&world.sheets, &world.typical, &known, &effort()).expect("a sheet");
    for (scene, sizes) in [(&why.encounter, 1..=2), (&why.team, 3..=4)] {
        let all: f64 = scene.iter().map(|one| one.share).sum();
        assert!((all - 1.0).abs() < 1e-9, "{scene:?}");
        let fits = |one: &coach::Matchup| {
            sizes.contains(&(1 + one.allies.len())) && sizes.contains(&one.enemies.len())
        };
        assert!(scene.iter().all(fits), "{scene:?}");
    }
    assert!(why.encounter.iter().any(|one| one.finds));
    assert!(why.encounter.iter().any(|one| !one.finds));
    let seen = |seat: &Seat| {
        let there = |one: &coach::Matchup| {
            let mut all = one.allies.iter().chain(&one.enemies);
            all.any(|who| Some(who) == seat.champion.as_ref())
        };
        why.team.iter().any(there)
    };
    assert!(
        known.allies.iter().chain(&known.enemies).all(seen),
        "{:?}",
        why.team
    );
}

#[test]
fn a_stat_is_worth_what_its_scenes_come_to() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(15);
    let seats = team(world, &mut draw, |_| true);
    // Whoever nobody knows is played by the lane's cast.
    let mut table = coach::Typical::default();
    for (seat, (_, lane)) in team(world, &mut draw, |_| true).into_iter().zip(LANES) {
        let champion = seat.champion.unwrap_or_default();
        let only = coach::Extra {
            champion,
            share: 1.0,
        };
        table.cast.insert(lane.to_string(), vec![only]);
    }
    let found = worth(&world.sheets, &table, &seats, 4);
    assert_eq!(found.len(), seats.len());
    for one in &found {
        for stat in &one.stats {
            let sum: f64 = stat.scenes.iter().zip(one.often).map(|(s, o)| s * o).sum();
            assert!((sum - stat.total).abs() < 1e-9);
        }
        let health = one.stats.iter().find(|stat| stat.stat == "Health");
        assert!(health.expect("a plain component").total > 0.0, "{one:?}");
    }
    assert!(worth(&world.sheets, &world.typical, &[Seat::of("Nobody")], 1).is_empty());
}
