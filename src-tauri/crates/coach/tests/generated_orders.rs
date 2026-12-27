//! Making the table from an old one, made before anybody counted how abilities are ranked up.

mod common;

use coach::tested::{Tested, KEPT};
use coach::{generate_from, Making, Stop, Typical};
use common::keys::{check_keys, number};
use common::{kits, played, world, World, LANES};
use fighters::Sheets;
use gamedata::Champion;

/// The same points with the first three in another order, one that `starts` does not have.
fn begun_otherwise(order: &str, starts: &[u32]) -> Option<String> {
    let turns = [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let begins = turns.iter().map(|turn| {
        let letters = turn.iter().filter_map(|&at| order.chars().nth(at));
        letters.collect::<String>()
    });
    let untried = begins
        .into_iter()
        .find(|start| !starts.contains(&number(start)));
    untried.map(|start| start + &order[3..])
}

/// One champion of each lane, played there alone.
fn five(world: &World) -> Vec<Champion> {
    let mut all: Vec<Champion> = Vec::new();
    for (_, lane) in LANES {
        let ids = played(world, lane, |c| all.iter().all(|known| known.id != c.id));
        let one = world.champions.iter().find(|c| Some(&c.id) == ids.first());
        let mut one = one.expect("somebody plays it").clone();
        if let Some(rates) = &mut one.position_rates {
            rates.retain(|at, _| at == lane);
        }
        all.push(one);
    }
    all
}

#[test]
fn an_order_nobody_tried_is_not_kept_from_an_old_table() {
    let Some(world) = world() else { return };
    let tested: Tested = serde_json::from_str(KEPT).expect("the table reads");
    let sheets = Sheets::new(
        &five(world),
        kits().expect("read before"),
        world.gear.clone(),
    );
    let made = |rounds: usize, before: Option<&Typical>| {
        let making = Making {
            threads: 4,
            rounds,
            before,
            tested: Some(&tested),
            stop: Stop::default(),
        };
        let made = generate_from(&sheets, &world.gear, &making, &mut |_| {});
        made.expect("nobody stops it").table
    };
    let check = |table: &Typical| {
        for (who, lanes) in &table.builds {
            for (lane, build) in lanes {
                let lane = LANES.iter().find(|(_, name)| name == lane);
                let keys = tested.keys(who, lane.expect("one of the five").0);
                check_keys(who, keys.expect("many play it"), &build.skills);
            }
        }
    };
    let mut old = made(1, None);
    check(&old);
    let mut untried = 0;
    for (who, lanes) in &mut old.builds {
        for (lane, build) in lanes {
            let lane = LANES.iter().find(|(_, name)| name == lane);
            let keys = tested.keys(who, lane.expect("one of the five").0);
            let starts = &keys.expect("many play it").starts;
            if let Some(order) = begun_otherwise(&build.skills, starts) {
                build.skills = order;
                untried += 1;
            }
        }
    }
    assert!(
        untried >= 3,
        "only {untried} can begin in a way nobody tried"
    );
    // No round after it, which would work every build out again: what is there was kept.
    let again = made(0, Some(&old));
    let orders = again.builds.values().flat_map(|lanes| lanes.values());
    let left = orders.filter(|build| !build.skills.is_empty()).count();
    assert_eq!(
        left,
        old.builds.len() - untried,
        "the others are as they were"
    );
    for (who, lanes) in &again.builds {
        let kept = lanes.iter().filter(|(_, build)| !build.skills.is_empty());
        for (lane, build) in kept {
            assert_eq!(build.skills, old.builds[who][lane].skills, "{who}");
        }
    }
}
