//! The engine only chooses among the orders of the abilities that real players have tried with the
//! champion: what is finished first and second, and the first three levels.

mod common;

use advisor::Lane;
use coach::tested::{Keys, Tested, KEPT};
use coach::{advise_skills_with, Match, Seat, SkillAdvice, Typical};
use common::keys::{at_each_level, check_keys, finished, number};
use common::rules::check_order;
use common::tries::little;
use common::{world, World, LANES};

fn kept() -> Typical {
    let tested: Tested = serde_json::from_str(KEPT).expect("the table reads");
    Typical {
        tested: Some(tested),
        ..Typical::default()
    }
}

/// The table with these orders for one champion, in whatever lane.
fn only(who: &str, pairs: &[u32], starts: &[u32]) -> Typical {
    let mut table = kept();
    let keys = Keys {
        pairs: pairs.to_vec(),
        starts: starts.to_vec(),
    };
    let tested = table.tested.as_mut().expect("just put there");
    let lanes = tested.skills.get_mut(who).expect("somebody plays it");
    lanes.values_mut().for_each(|one| *one = keys.clone());
    table
}

fn asked(world: &World, table: &Typical, who: &str, lane: Lane, ranks: [u8; 4]) -> SkillAdvice {
    let mut known = Match {
        me: Seat::at(who, lane),
        ..Match::default()
    };
    let level: u8 = ranks.iter().sum();
    if level > 0 {
        known.minute = f64::from(level);
        (known.me.level, known.me.ranks) = (Some(level + 1), Some(ranks));
    }
    let told = advise_skills_with(&world.sheets, table, &known, &little());
    told.unwrap_or_else(|| panic!("{who}: no answer"))
}

/// Without optimisation each takes a while, and one in so many has to do.
const EVERY: usize = if cfg!(debug_assertions) { 8 } else { 1 };

#[test]
fn whoever_is_in_the_table_finishes_first_and_second_and_begins_with_what_was_tried() {
    let Some(world) = world() else { return };
    let table = kept();
    let tested = table.tested.as_ref().expect("just put there");
    let all = world.champions.iter().flat_map(|champion| {
        let lanes = LANES.iter().filter(|(_, name)| {
            let lanes = &tested.skills[&champion.id];
            lanes.contains_key(*name)
        });
        lanes.map(move |&(lane, _)| (champion, lane))
    });
    let mut seen = 0;
    for (champion, lane) in all.step_by(EVERY) {
        let keys = tested.keys(&champion.id, lane).expect("in the table");
        let advice = asked(world, &table, &champion.id, lane, [0; 4]);
        check_order(champion, &advice.order);
        check_keys(&champion.id, keys, &advice.order);
        if let Some((order, _)) = &advice.second {
            check_keys(&champion.id, keys, order);
        }
        seen += 1;
    }
    assert!(seen > 25, "{seen} champions and lanes");
}

/// Ahri, for having nothing special: three basic abilities of five ranks.
const WHO: &str = "Ahri";

#[test]
fn the_fights_choose_among_what_was_tried_and_nothing_else() {
    let Some(world) = world() else { return };
    for (pair, start) in [(12, 123), (23, 321), (31, 131)] {
        let table = only(WHO, &[pair], &[start]);
        let order = asked(world, &table, WHO, Lane::Middle, [0; 4]).order;
        assert_eq!(finished(&order), pair, "{order}");
        assert_eq!(number(&order[..3]), start, "{order}");
        // A point in each by the fourth level, and from there on one after the other.
        assert_eq!(
            at_each_level(&order)[3]
                .iter()
                .filter(|&&rank| rank > 0)
                .count(),
            3,
            "{order}"
        );
        assert_eq!(&order[5..6], "R", "{order}");
    }
}

#[test]
fn whoever_puts_the_first_three_points_in_one_ability_may_leave_another_for_later() {
    let Some(world) = world() else { return };
    let ask = |starts: &[u32]| {
        let table = only(WHO, &[12], starts);
        asked(world, &table, WHO, Lane::Middle, [0; 4]).order
    };
    let missing = |order: &str| at_each_level(order)[3].contains(&0);
    let each = ask(&[121]);
    assert_eq!(each.find('E'), Some(3), "{each}");
    // Then the fights say when, and the start is still one of those the game accepts.
    let free = ask(&[111, 121]);
    assert_eq!((number(&free[..3]), finished(&free)), (121, 12), "{free}");
    assert!(missing(&free[..4]) || free.find('E') == Some(3), "{free}");
}

#[test]
fn the_points_already_spent_are_built_upon() {
    let Some(world) = world() else { return };
    let table = only(WHO, &[12, 13, 23], &[123, 213]);
    let next = |ranks: [u8; 4]| asked(world, &table, WHO, Lane::Middle, ranks).order;
    // The start that begins like this one.
    assert_eq!(&next([1, 0, 0, 0])[..2], "WE");
    assert_eq!(&next([1, 1, 0, 0])[..1], "E");
    // On the way to finish W, which only goes with E after it. No fifth rank before level 9.
    let order = next([1, 3, 1, 0]);
    assert!(order.starts_with("RWEW"), "{order}");
    // Finished Q, and further with E than with W.
    let order = next([5, 1, 3, 1]);
    assert!(order.starts_with("RE"), "{order}");
}

/// Nobody finishes E first, and somebody nearly has.
#[test]
fn whoever_goes_a_way_nobody_tried_is_told_what_a_champion_without_data_is() {
    let Some(world) = world() else { return };
    let (table, mut free) = (only(WHO, &[12], &[123]), kept());
    let tested = free.tested.as_mut().expect("just put there");
    tested.skills.remove(WHO);
    for ranks in [[1, 1, 4, 1], [1, 1, 5, 1]] {
        let ask = |table: &Typical| asked(world, table, WHO, Lane::Middle, ranks);
        assert_eq!(ask(&table), ask(&free));
    }
    let order = asked(world, &table, WHO, Lane::Middle, [3, 1, 1, 1]).order;
    assert!(order.starts_with("QWQ"), "{order}");
}

/// Over the table the app comes with, when there is one.
#[test]
fn every_build_of_the_usual_ones_ranks_up_as_was_tried() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../resources/data/typical.json"
    );
    let text = std::fs::read_to_string(path).ok();
    let table: Option<Typical> = text.and_then(|text| serde_json::from_str(&text).ok());
    let tested = table.as_ref().and_then(|table| table.tested.as_ref());
    let (Some(table), Some(tested)) = (&table, tested.filter(|one| !one.skills.is_empty())) else {
        eprintln!("skipped: no table with orders of abilities in resources/data");
        return;
    };
    for (who, lanes) in &table.builds {
        for (lane, build) in lanes {
            let lane = LANES.iter().find(|(_, name)| name == lane);
            let keys = tested.keys(who, lane.expect("one of the five").0);
            if let Some(keys) = keys {
                check_keys(who, keys, &build.skills);
            }
        }
    }
}
