//! A champion is played in more than one way, and each has its own keystone, ability to finish first
//! and items. What somebody did already tells which one, and the rest of the answer goes with it.

mod common;

use coach::tested::{first_ability, keystone, Choices, Keys, ALL};
use coach::{advise_skills_with, Lane, Match, Seat, Typical};
use common::mixes::{finished_first, kept, refused};
use common::tries::{all, apart, brings, buys, drawn, finished, large, little, often, played};
use common::{holding, world, World};

/// Everybody tried all there is with `who`, but for these choices with these things.
fn styles(world: &World, who: &str, never: &[(u32, u32)]) -> Typical {
    let mut table = played(world, who, &all(world), &[], &often);
    let tested = table.tested.as_mut().expect("just counted");
    let lanes = tested.champions[who].keys().cloned();
    let choices = Choices {
        apart: apart(never),
        ..Choices::default()
    };
    let lanes = lanes.map(|lane| (lane, choices.clone()));
    tested.choices.insert(who.to_string(), lanes.collect());
    // The abilities in any order: what is finished first and second, and the first three levels.
    let keys = Keys {
        pairs: vec![12, 13, 21, 23, 31, 32],
        starts: vec![123, 132, 213, 231, 312, 321],
    };
    let everywhere = [(ALL.to_string(), keys)].into();
    tested.skills.insert(who.to_string(), everywhere);
    table
}

fn never(choice: u32, items: &[u32]) -> Vec<(u32, u32)> {
    items.iter().map(|&id| (choice, id)).collect()
}

const FLEET: u32 = 8021;
const COMET: u32 = 8229;

#[test]
fn the_keystone_somebody_brought_decides_the_style_of_the_items() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(1, 0), (2, 2), (3, 3)] {
        let (who, mut known) = drawn(world, seed, lane);
        let ask = |known: &Match, table: &Typical| buys(world, table, known).order;
        known.me.runes = Some(vec![FLEET]);
        let free = ask(&known, &styles(world, &who, &[]));
        let table = styles(
            world,
            &who,
            &never(keystone(FLEET), &large(world, &free)[..3]),
        );
        let order = ask(&known, &table);
        assert!(large(world, &order).len() >= 5, "{who}: {order:?}");
        let odd = |order: &[u32]| large(world, &free)[..3].iter().any(|id| order.contains(id));
        assert!(!odd(&order), "{who}: {order:?}");
        // Of whoever brings another one it says nothing.
        known.me.runes = Some(vec![COMET]);
        assert_eq!(ask(&known, &table), ask(&known, &styles(world, &who, &[])));
    }
}

#[test]
fn the_ability_somebody_finished_first_decides_the_items_too() {
    let Some(world) = world() else { return };
    let (who, mut known) = drawn(world, 4, 0);
    (known.minute, known.me.level) = (14.0, Some(9));
    let ask = |known: &Match, table: &Typical| large(world, &buys(world, table, known).order);
    let free = ask(&known, &styles(world, &who, &[]));
    let table = styles(world, &who, &never(first_ability(1), &free[..2]));
    known.me.ranks = Some([1, 5, 2, 1]);
    let order = ask(&known, &table);
    assert!(
        !free[..2].iter().any(|id| order.contains(id)),
        "{who}: {order:?}"
    );
    // The points spent say more than what was meant to be done.
    known.me.skills = Some("QWEQQRQEQEREEWWRWW".to_string());
    assert_eq!(ask(&known, &table), order);
    known.me.ranks = None;
    assert_ne!(ask(&known, &table), order);
}

#[test]
fn the_finished_item_decides_the_rest() {
    let Some(world) = world() else { return };
    let (who, mut known) = drawn(world, 5, 2);
    known.minute = 14.0;
    let table = styles(world, &who, &[]);
    let free = large(world, &buys(world, &table, &known).order);
    let mine = free[0];
    known.me.items = holding(&[mine]);
    (known.me.level, known.me.ranks) = (Some(3), Some([1, 1, 1, 0]));
    let skills = |table: &Typical| {
        let told = advise_skills_with(&world.sheets, table, &known, &little());
        // The three points already spent come before those that are told.
        let order = format!("QWE{}", told.expect("a sheet").order);
        finished_first(&order).expect("a whole order")
    };
    let first = skills(&table);
    let other = skills(&styles(world, &who, &[(first_ability(first), mine)]));
    assert_ne!(first, other, "{who}: nobody finishes it first with {mine}");
}

#[test]
fn a_choice_nobody_makes_refuses_nothing() {
    let Some(world) = world() else { return };
    let (who, mut known) = drawn(world, 6, 0);
    known.me.runes = Some(vec![FLEET]);
    let free = buys(world, &styles(world, &who, &[]), &known);
    // No item at all goes with it: the build is the one of whoever brought anything else.
    let alone = never(keystone(FLEET), &finished(world));
    assert_eq!(
        buys(world, &styles(world, &who, &alone), &known).order,
        free.order,
        "{who}"
    );
}

/// Before a match nothing is decided, and the page and the purchases are chosen for each other.
#[test]
fn the_page_and_its_purchases_go_together_before_a_match() {
    let Some(world) = world() else { return };
    for (seed, lane) in [(7, 0), (8, 2)] {
        let (who, known) = drawn(world, seed, lane);
        let free = brings(world, &styles(world, &who, &[]), &known);
        let best = free.page.runes[0];
        let items = large(world, &free.order);
        let pairs = never(keystone(best), &items[..2]);
        let told = brings(world, &styles(world, &who, &pairs), &known);
        let both = |id: &u32| pairs.contains(&(keystone(told.page.runes[0]), *id));
        assert!(!told.order.iter().any(both), "{who}: {told:?}");
        assert!(large(world, &told.order).len() >= 4, "{who}: {told:?}");
    }
}

/// Real choices of real champions, whoever comes out: each keystone and each ability people use.
#[test]
fn choices_nobody_makes_together_do_not_come_together_even_in_a_rare_style() {
    let Some(world) = world() else { return };
    let table = kept();
    let tested = table.tested.as_ref().expect("just read");
    let mut rare = vec![("TwistedFate".to_string(), Lane::Middle, 8008)];
    for (seed, lane) in [(1, 0), (2, 1), (3, 2), (4, 4)] {
        let (who, known) = drawn(world, seed, lane);
        let lane = known.me.lane.expect("drawn there");
        let runes = &tested.tried(&who, lane).expect("played").runes;
        rare.extend(
            runes
                .iter()
                .filter(|&&id| is_keystone(world, id))
                .map(|&id| (who.clone(), lane, id)),
        );
    }
    for (who, lane, rune) in rare {
        let mut known = Match {
            me: Seat::at(&who, lane),
            ..Match::default()
        };
        known.me.runes = Some(vec![rune]);
        let skills = advise_skills_with(&world.sheets, &table, &known, &little());
        let skills = skills.expect("a sheet").order;
        known.me.skills = Some(skills.clone());
        let answer = buys(world, &table, &known);
        let second = answer.runner_up.map(|(order, _)| order);
        for order in [Some(answer.order), second].into_iter().flatten() {
            let odd = refused(tested, (&who, lane), &order, &[rune], &skills);
            assert_eq!(odd, [], "{who} with {rune}: {order:?} {skills}");
            assert!(large(world, &order).len() >= 4, "{who}: {order:?}");
        }
    }
}

fn is_keystone(world: &World, id: u32) -> bool {
    world
        .gear
        .runes
        .iter()
        .any(|rune| rune.id == id && rune.row == 0)
}
