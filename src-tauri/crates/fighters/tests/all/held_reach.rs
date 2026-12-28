//! How far a key that moves the champion gets when it is held as a usual player holds it.

use super::common::{at_11, close, fighter, read_gear, read_kits};
use fighters::{prepare, Person, Sheets};
use gamedata::kit::{Slot, When};

/// Vi's Q dashes 250. With nothing left that grows but the way, it is held for half of its time.
fn dash_of_a_punch_that_reaches(far: f64) -> f64 {
    let (champions, mut kits) = read_kits();
    let kit = kits.get_mut(&gamedata::kit_key("Vi")).expect("Vi has a sheet");
    let punch = kit.abilities.iter_mut().find(|ability| ability.slot == Slot::Q).expect("Vi has a Q");
    punch.hits.retain(|hit| hit.when != When::AtBest);
    punch.charge.as_mut().expect("it is held").reach = Some(far);
    let sheets = Sheets::new(&champions, kits, read_gear());
    let vi = prepare(&sheets, &at_11("Vi")).expect("the champion has a sheet").with(&[]);
    vi.abilities[0].dash
}

#[test]
fn a_dash_held_halfway_goes_half_of_the_way_farther() {
    close(dash_of_a_punch_that_reaches(725.0), 487.5);
}

#[test]
fn holding_never_makes_a_dash_shorter() {
    close(dash_of_a_punch_that_reaches(100.0), 250.0);
}

/// Zac's E held to its most, at these ranks of it.
fn sling_of_rank(rank: u8) -> f64 {
    let zac = Person { ranks: Some([5, 1, rank, 2]), ..at_11("Zac") };
    let made = fighter(&zac, &[]);
    made.abilities[2].dash
}

#[test]
fn a_reach_that_grows_with_the_rank_takes_the_dash_with_it() {
    // 1200 to 1800, 150 more each rank, and as much of it is dashed by a key held as long.
    let first = sling_of_rank(1);
    close(sling_of_rank(3) / first, 1500.0 / 1200.0);
    close(sling_of_rank(5) / first, 1800.0 / 1200.0);
}
