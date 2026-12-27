//! How strong a champion is by the fights alone: only its own kit and numbers may tell.

mod common;

use std::path::Path;

use coach::force::{Arena, Force, Measure, Own, Teams};
use coach::tested::KEPT;
use common::arena::{small, Small, ORIGINAL};
use common::matches::THREADS;
use common::{world, World};

const MATCHES: usize = 4;

fn list(small: &Small, change: impl Fn(Vec<Teams>) -> Vec<Teams>) -> Force {
    let arena = Arena::new(&small.sheets, &small.typical, THREADS).expect("enough champions");
    let drawn = change(arena.drawn(MATCHES, 3));
    let tally = arena.count(&drawn).expect("no fight is refused");
    tally.told(Measure::Won)
}

fn usual(world: &World) -> Force {
    list(&small(world, |_| 1.0), |drawn| drawn)
}

fn top<'a>(force: &'a Force, id: &str) -> &'a Own {
    &force.lanes["top"].champions[id]
}

#[test]
fn the_same_kit_ties_and_with_greater_numbers_it_is_ahead() {
    let Some(world) = world() else { return };
    let force = usual(world);
    let [one, twin, giant] = [ORIGINAL, "Twin", "Giant"].map(|id| top(&force, id));
    let alone = |own: &Own| (own.mean, own.margin, own.moments.clone(), own.fights);
    assert_eq!(alone(one), alone(twin));
    assert!(giant.mean > one.mean + 5.0, "{giant:?} over {one:?}");
    let ahead = giant.moments.iter().zip(&one.moments);
    assert!(ahead.clone().all(|(giant, one)| giant[0] >= one[0]));
}

#[test]
fn the_usual_pick_is_the_mean_of_the_lane_and_every_number_is_one() {
    let Some(world) = world() else { return };
    let force = usual(world);
    assert_eq!(
        (force.minutes.as_slice(), force.lanes.len()),
        (&[10, 18, 26, 34][..], 5)
    );
    for (lane, of) in &force.lanes {
        assert!(!of.proven, "nobody held {lane} against real matches");
        let all = of.champions.values();
        let mean = all.clone().map(|own| own.mean).sum::<f64>() / all.len() as f64;
        assert!(mean.abs() < 0.02, "{lane}: {mean}");
        for own in all {
            let sound = own.margin.is_finite() && own.moments.len() == 4;
            assert!(sound && own.beats <= own.faced && own.fights > 0, "{own:?}");
        }
    }
    let counted = force.lanes.values().flat_map(|of| of.champions.values());
    let fights: u64 = counted.map(|own| u64::from(own.fights)).sum();
    assert_eq!(force.fights, fights);
}

#[test]
fn the_side_of_the_map_changes_nothing() {
    let Some(world) = world() else { return };
    let small = small(world, |_| 1.0);
    let turned = |drawn: Vec<Teams>| drawn.into_iter().map(|[one, two]| [two, one]).collect();
    assert_eq!(list(&small, |drawn| drawn), list(&small, turned));
}

/// Neither how often anybody is picked nor what real players tried: the table brings the builds, and
/// that is all of it that counts.
#[test]
fn nothing_that_came_of_real_matches_is_read() {
    let Some(world) = world() else { return };
    let mut other = small(world, |at| 0.1 + (at % 7) as f64);
    other.typical.tested = Some(serde_json::from_str(KEPT).expect("the table reads"));
    assert_eq!(usual(world), list(&other, |drawn| drawn));
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/force");
    for file in ["arena.rs", "draws.rs", "field.rs", "fights.rs", "tally.rs"] {
        let text = std::fs::read_to_string(folder.join(file)).expect("a file of the module");
        let code = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"));
        for line in code {
            let read = ["draft", "tested", "strength", "_rates", "everyone("];
            let found = read.iter().find(|word| line.contains(**word));
            assert!(found.is_none(), "{file} reads {found:?}: {line}");
        }
    }
}
