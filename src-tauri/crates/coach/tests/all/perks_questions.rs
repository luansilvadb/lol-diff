//! The time a page of runes takes goes by the machine, and by the questions asked, which are the
//! same on any: these hold the two rules that keep them few.

use coach::{try_advise_perks, Effort, Lane, Match, Seat, Typical};

use crate::common::{shipped, world, World};

/// The questions it takes to choose the page of this champion: what its time goes by, and the same
/// on any machine.
fn questions(world: &World, table: &Typical, who: &str, lane: Lane) -> usize {
    let known = Match {
        me: Seat::at(who, lane),
        ..Match::default()
    };
    let page = try_advise_perks(&world.sheets, table, &known, &Effort::default());
    page.expect("a sheet").calls
}

/// The best two pages of these go with one build. A build for each takes some 2700.
#[test]
fn a_page_that_one_build_goes_with_asks_for_one() {
    let world = world().expect("it fails by itself where a file is missing");
    let table = shipped();
    for (who, lane) in [("LeeSin", Lane::Jungle), ("Shaco", Lane::Jungle)] {
        let asked = questions(world, &table, who, lane);
        assert!(asked < 2200, "{asked} questions for {who}");
    }
}

/// These need a build for each of their two best pages, unlike where nothing chosen is apart. The
/// second takes half the work of the first: at the whole of it, this is some 1.85 times as much.
#[test]
fn a_page_that_needs_two_builds_takes_little_more_than_one() {
    let world = world().expect("it fails by itself where a file is missing");
    let table = shipped();
    let mut alike = table.clone();
    let tested = alike.tested.as_mut().expect("it goes along");
    tested.choices.clear();
    for (who, lane) in [("Katarina", Lane::Middle), ("Ekko", Lane::Jungle)] {
        let two = questions(world, &table, who, lane);
        let one = questions(world, &alike, who, lane);
        assert!(10 * two < 17 * one, "{who}: {two} questions, {one} with one build");
        assert!(4 * two > 5 * one, "{who} asks for one build only: {two} and {one}");
    }
}
