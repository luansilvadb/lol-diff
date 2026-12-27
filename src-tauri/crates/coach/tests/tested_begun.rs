//! One part goes into many items: in the bag, it lets in something that nobody has there only where
//! nothing that was tried there is made of it. What was being recommended and is begun stays.

mod common;

use coach::tested::Tried;
use coach::{Match, Typical};
use common::tries::{
    all, apart, boots, but, buys, drawn, finished, large, made, often, part, played,
};
use common::{holding, world, World};

const DAGGER: u32 = 1042;
/// The only pair made of a Dagger.
const GREAVES: u32 = 3006;

/// Whoever comes out here, by seed and lane. Some would rather have another item for the same part,
/// and say nothing of the rule.
const DRAWN: [(u64, usize); 8] = [
    (10, 2),
    (1, 0),
    (3, 3),
    (4, 1),
    (7, 3),
    (8, 0),
    (11, 2),
    (12, 3),
];

fn table(world: &World, who: &str, tried: &Tried) -> Typical {
    played(world, who, tried, &[], &often)
}

/// The same person later on with these items, who was told nothing before.
fn begun(known: &Match, minute: f64, items: &[u32]) -> Match {
    let mut begun = known.clone();
    begun.minute = minute;
    begun.me.items = holding(items);
    begun
}

#[test]
fn a_part_that_an_item_tried_first_is_made_of_lets_in_no_other() {
    let Some(world) = world() else { return };
    let mut seen = 0;
    for (seed, lane) in DRAWN {
        let (who, known) = drawn(world, seed, lane);
        let wanted = large(world, &buys(world, &world.typical, &known).order)[0];
        let part = part(world, wanted);
        let of_it = made(world, &finished(world), part);
        let known = begun(&known, 5.0, &[part]);
        let next = |tried: &Tried| {
            let order = buys(world, &table(world, &who, tried), &known).order;
            large(world, &order)[0]
        };
        if of_it.len() < 2 || next(&all(world)) != wanted {
            continue;
        }
        seen += 1;
        let others = Tried {
            first: but(&finished(world), &[wanted]),
            ..all(world)
        };
        assert_ne!(next(&others), wanted, "{who}: {part} is of others too");
        // Nobody begins with anything made of it: then that is what it says.
        let nothing = Tried {
            first: but(&finished(world), &of_it),
            unworn: made(world, &boots(world), part),
            ..all(world)
        };
        assert_eq!(next(&nothing), wanted, "{who} goes on with {part}");
        let never = Tried {
            items: but(&finished(world), &[wanted]),
            ..nothing
        };
        assert_ne!(next(&never), wanted, "{who} was never seen with it");
    }
    assert!(seen >= 3, "{seen} went on with what they had begun");
}

#[test]
fn a_part_of_an_item_that_goes_with_what_is_held_lets_in_no_other() {
    let Some(world) = world() else { return };
    let mut seen = 0;
    for (seed, lane) in DRAWN {
        let (who, known) = drawn(world, seed, lane);
        let first = large(world, &buys(world, &world.typical, &known).order)[0];
        let next = |tried: &Tried, items: &[u32]| {
            let known = begun(&known, 14.0, items);
            let order = buys(world, &table(world, &who, tried), &known).order;
            large(world, &order)[0]
        };
        let wanted = next(&all(world), &[first]);
        let part = part(world, wanted);
        let of_it = but(&made(world, &finished(world), part), &[first]);
        if of_it.len() < 2 || next(&all(world), &[first, part]) != wanted {
            continue;
        }
        seen += 1;
        let split = |others: &[u32], unworn: Vec<u32>| Tried {
            apart: apart(&others.iter().map(|&id| (first, id)).collect::<Vec<_>>()),
            unworn,
            ..all(world)
        };
        let one = split(&[wanted], Vec::new());
        assert_ne!(next(&one, &[first, part]), wanted, "{who}: {part}");
        let none = split(&of_it, made(world, &boots(world), part));
        assert_eq!(next(&none, &[first, part]), wanted, "{who}: {part}");
    }
    assert!(seen >= 3, "{seen} went on with what they had begun");
}

#[test]
fn boots_nobody_wears_are_not_told_for_a_part_of_something_that_was_tried() {
    let Some(world) = world() else { return };
    let items = finished(world);
    for (seed, lane) in [(3, 3), (7, 1), (8, 0)] {
        let (who, known) = drawn(world, seed, lane);
        let known = begun(&known, 5.0, &[DAGGER]);
        // With no other pair to choose from, whatever the fights say of this one.
        let told = |first: Vec<u32>| {
            let tried = Tried {
                first,
                unworn: boots(world),
                ..all(world)
            };
            let order = buys(world, &table(world, &who, &tried), &known).order;
            order.contains(&GREAVES)
        };
        assert!(!told(items.clone()), "{who}: a Dagger is of many items");
        let others = but(&items, &made(world, &items, DAGGER));
        assert!(told(others), "{who}: nobody begins with one made of it");
    }
}

#[test]
fn what_was_being_recommended_and_is_begun_stays_until_it_is_done() {
    let Some(world) = world() else { return };
    let (who, known) = drawn(world, 10, 2);
    let mut before = buys(world, &table(world, &who, &all(world)), &known).previous;
    // Enough happened for everything to be weighed again.
    before.reopened = true;
    let wanted = large(world, &before.order)[0];
    before.order.retain(|id| !boots(world).contains(id));
    let next = |tried: &Tried, first: u32, part: u32| {
        let mut known = begun(&known, 6.0, &[part]);
        let mut previous = before.clone();
        previous.order.retain(|&id| id != first);
        previous.order.insert(0, first);
        known.previous = Some(previous);
        buys(world, &table(world, &who, tried), &known).order[0]
    };
    let late = Tried {
        first: but(&finished(world), &[wanted]),
        ..all(world)
    };
    assert_eq!(next(&late, wanted, part(world, wanted)), wanted, "{who}");
    let unworn = Tried {
        unworn: vec![GREAVES],
        ..all(world)
    };
    assert_eq!(next(&unworn, GREAVES, DAGGER), GREAVES, "{who}");
}
